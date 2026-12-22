//! Release builds of the stand-in and the callers shared with the binding benchmark.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use super::{Driver, PYTHON, Repo, c, command, export};
use crate::project::output;
use crate::toolchain::exe;
use crate::{Error, Result, clear, run};

pub const BUILD: &str = "target/export/moq/target";
const STATIC: &str = "target/export/moq/target/static";
const MANIFEST: &str = "target/export/moq/Cargo.toml";
const LIB: &str = if cfg!(windows) {
	"moq.dll"
} else if cfg!(target_os = "macos") {
	"libmoq.dylib"
} else {
	"libmoq.so"
};

/// How GCC and Clang compile `moq.cpp`.
pub const CXXFLAGS: &[&str] = &[
	"-std=c++23",
	"-fno-exceptions",
	"-fno-rtti",
	"-pedantic",
	"-Wall",
	"-Wextra",
	"-Wshadow",
	"-Werror",
];

#[derive(Debug, PartialEq, Eq)]
pub enum Caller {
	All,
	Node,
	Static(Program),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Program {
	Cpp,
	Swift,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Feature {
	Python,
	C,
	Kotlin,
	Node,
}

impl Feature {
	pub fn parse(arg: &OsString) -> Result<Self> {
		match arg.to_str() {
			Some("python") => Ok(Self::Python),
			Some("c") => Ok(Self::C),
			Some("kotlin") => Ok(Self::Kotlin),
			Some("node") => Ok(Self::Node),
			_ => Err(Error::msg(format!("unknown moq feature {arg:?}"))),
		}
	}
}

fn cargo(repo: &Repo, verb: &str) -> Result<Command> {
	let mut cmd = command(repo, "cargo")?;
	cmd.env("RUSTFLAGS", c::RUSTFLAGS).args([
		verb,
		"--color=never",
		"--locked",
		"--quiet",
		"--release",
		"--manifest-path",
		MANIFEST,
	]);
	Ok(cmd)
}

pub fn build(repo: &Repo, features: &[Feature]) -> Result<()> {
	let out = repo.root().join("ffi/target/export/moq");
	for feature in features {
		// Only `cargo rustc` can pass the C build's link report to moq alone.
		let mut cmd = cargo(repo, if *feature == Feature::C { "rustc" } else { "build" })?;
		cmd.args(["--lib", "--features"]);
		match feature {
			// Cargo's target may be on a separate mbx volume. Preserve the
			// extension before C builds without unresolved CPython imports.
			Feature::Python => {
				run(cmd.arg("python"))?;
				let dest = out.join("python").join(LIB);
				if dest.try_exists()? {
					fs::remove_file(&dest)?;
				}
				fs::copy(out.join("target/release").join(LIB), dest)?;
			}
			Feature::C => {
				c::native(cmd.arg("c"), Some(&out.join("target")))?;
			}
			Feature::Kotlin | Feature::Node => {
				// Keep each shipping variant's Cargo fingerprints warm.
				let name = if *feature == Feature::Node { "node" } else { "kotlin" };
				run(cmd.arg(name).arg("--target-dir").arg(out.join("target").join(name)))?;
				if *feature == Feature::Node {
					fs::copy(out.join("target/node/release").join(LIB), out.join("node/moq.node"))?;
				}
			}
		}
	}
	Ok(())
}

impl Caller {
	pub fn run(self, repo: &Repo, driver: &Driver<'_>) -> Result<()> {
		let dir = repo.root().join("ffi");
		if let Self::Static(program) = self {
			// Separate from the full export so both builds stay fresh.
			let mut cmd = cargo(repo, "rustc")?;
			cmd.args(["--target-dir", STATIC, "--lib", "--crate-type", "staticlib"]);
			cmd.args(["--features", "c"]);
			c::native(&mut cmd, Some(&dir.join(STATIC)))?;
			return program.run(repo, Path::new(STATIC));
		}
		if self == Self::All {
			build(repo, &[Feature::Python, Feature::C, Feature::Kotlin])?;
			Program::Cpp.run(repo, Path::new(BUILD))?;
			let native = fs::read_to_string(dir.join(BUILD).join("moq-native"))?;
			run(command(repo, "cc")?
				.args([
					"-std=c11",
					"-pedantic",
					"-Wall",
					"-Wextra",
					"-Werror",
					"-I",
					"target/export/moq/include",
					"moq/moq.c",
					"target/export/moq/target/release/libmoq.a",
				])
				.args(native.split_whitespace())
				.args(["-o", "target/moq-test"]))?;
			run(&mut command(repo, dir.join("target/moq-test"))?)?;
			kotlin(repo)?;
			python(repo)?;
			Program::Swift.run(repo, Path::new(BUILD))?;
			go_module(repo, "target/moq-go", "moq/moq.go")?;
			for (cwd, args) in [
				("target/moq-go/export", ["vet", "./..."]),
				("target/moq-go", ["vet", "./..."]),
				("target/moq-go", ["run", "."]),
			] {
				run(command(repo, "go")?
					.current_dir(dir.join(cwd))
					.env("GOFLAGS", "-buildvcs=false")
					.args(args))?;
			}
		}
		build(repo, &[Feature::Node])?;
		node_program(repo, driver, "target/moq-node", "moq/moq.ts")?;
		run(command(repo, "tsc")?.args(["-p", "target/moq-node"]))?;
		let script = "target/moq-node/main.ts";
		run(command(repo, "node")?.arg(script))?;
		run(command(repo, "deno")?.args(["run", "--allow-read", "--allow-ffi", script]))?;
		run(command(repo, "bun")?.arg(script))
	}
}

impl Program {
	pub fn run(self, repo: &Repo, build: &Path) -> Result<()> {
		let dir = repo.root().join("ffi");
		let build = dir.join(build);
		let native = fs::read_to_string(build.join("moq-native"))?;
		if self == Self::Swift {
			swift(repo, Some((&build, &native)))?;
			return run(&mut command(repo, dir.join("target/moq-swift-test"))?);
		}
		let mut cmd = if cfg!(target_env = "msvc") {
			// The stand-in tests cl itself, even when fixtures use a CXX override.
			rust2_step::cl()?
		} else {
			rust2_step::cxx()?
		};
		cmd.current_dir(&dir);
		// OBS builds without exceptions or RTTI. Pass slash-prefixed MSVC linker flags
		// directly to cl, outside Git Bash's argument conversion.
		if cfg!(target_env = "msvc") {
			cmd.args([
				"-nologo",
				"-std:c++latest",
				"-permissive-",
				"-W4",
				"-WX",
				"-MD",
				"-EHs-c-",
				"-D_HAS_EXCEPTIONS=0",
				"-GR-",
				"-I",
				"target/export/moq/include",
				"moq/moq.cpp",
				"-Fotarget/moq-cpp-test.obj",
				"-Fetarget/moq-cpp-test.exe",
				"-link",
			])
			.arg(build.join("release/moq.lib"))
			.args(native.split_whitespace());
		} else {
			cmd.args(CXXFLAGS)
				.args(["-I", "target/export/moq/include", "moq/moq.cpp"])
				.arg(build.join("release/libmoq.a"))
				.args(native.split_whitespace())
				.args(["-o", "target/moq-cpp-test"]);
		}
		run(&mut cmd)?;
		run(&mut command(repo, dir.join("target").join(exe("moq-cpp-test")))?)
	}
}

fn kotlin(repo: &Repo) -> Result<()> {
	let coroutines =
		std::env::var_os("KOTLINX_COROUTINES").ok_or_else(|| Error::msg("KOTLINX_COROUTINES is unset".into()))?;
	clear(&repo.root().join("ffi/target/moq-kt"))?;
	run(command(repo, "kotlinc")?
		.env("JAVA_OPTS", "-Xmx2g -Xms128M")
		.args(["-Werror", "-cp"])
		.arg(&coroutines)
		.args(["target/export/moq/kotlin", "moq/moq.kt", "-d", "target/moq-kt"]))?;
	let path =
		std::env::join_paths([OsString::from("target/moq-kt"), coroutines]).map_err(|e| Error::msg(e.to_string()))?;
	run(command(repo, "kotlin")?
		.args(["-Djava.library.path=target/export/moq/target/kotlin/release", "-cp"])
		.arg(path)
		.arg("MoqKt"))
}

fn python(repo: &Repo) -> Result<()> {
	let src = "target/export/moq/python";
	run(command(repo, PYTHON)?
		.env("PYTHONPATH", src)
		.args(["-P", "-X", "dev", "-W", "error", "moq/moq.py"]))?;
	run(command(repo, "mypy")?.args([
		"--strict",
		"--python-version",
		"3.11",
		"--cache-dir",
		"target/mypy",
		"target/export/moq/python/moq.py",
		"target/export/moq/python/rust2_std",
	]))?;
	// Pyright resolves the imports beside the checked module.
	let dir = repo.root().join("ffi/target/moq-py");
	clear(&dir)?;
	fs::create_dir_all(&dir)?;
	run(command(repo, "cp")?
		.args([
			"-R",
			"target/export/moq/python/moq.py",
			"target/export/moq/python/rust2_std",
		])
		.arg(&dir))?;
	fs::copy(
		repo.root().join("ffi/tests/pyright.json"),
		dir.join("pyrightconfig.json"),
	)?;
	run(command(repo, "pyright")?.args([
		"-p",
		"target/moq-py/pyrightconfig.json",
		"target/moq-py/moq.py",
		"target/moq-py/rust2_std",
	]))
}

pub fn swift(repo: &Repo, caller: Option<(&Path, &str)>) -> Result<()> {
	let dir = repo.root().join("ffi");
	let libs = rust2_step::swift_libs(&dir)?;
	let module = dir.join("target/swift");
	clear(&module)?;
	fs::create_dir_all(module)?;
	let swiftc = |macos| -> Result<Command> {
		let mut cmd = command(repo, "swiftc")?;
		rust2_step::swift_target(&mut cmd, macos);
		cmd.args([
			"-warnings-as-errors",
			"-I",
			"target/swift-collections/build",
			"-I",
			"target/swift-std",
			"-I",
			"target/export/moq/swift",
			"-I",
			"target/export/moq/include/rust2",
		]);
		Ok(cmd)
	};
	run(swiftc(13)?.args(caller.is_none().then_some("-O")).args([
		"-swift-version",
		"6",
		"-parse-as-library",
		"-module-name",
		"Moq",
		"-emit-module",
		"-emit-module-path",
		"target/swift/Moq.swiftmodule",
		"-emit-library",
		"-static",
		"target/export/moq/swift/moq.swift",
		"-o",
		"target/swift/libMoq.a",
	]))?;
	let mut link = swiftc(15)?;
	link.args(["-I", "target/swift"]);
	if let Some((build, native)) = caller {
		link.args(["-parse-as-library", "moq/moq.swift", "target/swift/libMoq.a"])
			.args(libs)
			.arg(build.join("release/libmoq.a"))
			.args(native.split_whitespace())
			.args(["-o", "target/moq-swift-test"]);
	} else {
		link.args([
			"-O",
			"-I",
			"target/hooks",
			"moq/bench/export.swift",
			"target/swift/libMoq.a",
		])
		.args(libs)
		.args([
			"target/export/moq/target/release/libmoq.a",
			"target/hooks/libhooks.a",
			"-lpthread",
			"-ldl",
			"-lm",
			"-o",
			"target/bench-export-swift",
		]);
	}
	run(&mut link)
}

pub fn go_module(repo: &Repo, dir: &str, main: &str) -> Result<()> {
	let ffi = repo.root().join("ffi");
	let dir = ffi.join(dir);
	clear(&dir)?;
	fs::create_dir_all(&dir)?;
	run(command(repo, "cp")?
		.args(["-R", "target/export/moq/go"])
		.arg(dir.join("export")))?;
	let value = |program, args: &[&str]| -> Result<String> {
		let bytes = output(command(repo, program)?.args(args))?;
		String::from_utf8(bytes).map_err(|e| Error::msg(e.to_string()))
	};
	let platform = value("go", &["env", "GOOS", "GOARCH"])?;
	let mut lines = platform.lines();
	let (Some(os), Some(arch)) = (lines.next(), lines.next()) else {
		return Err(Error::msg("go env: missing platform".into()));
	};
	let lib = format!("libmoq_{os}_{arch}.a");
	let rt = dir.join("export/rt");
	if !fs::read_to_string(rt.join("rt.go"))?.contains(&format!("LDFLAGS: ${{SRCDIR}}/{lib}")) {
		return Err(Error::msg(format!("the export's Go links no {lib}")));
	}
	let version = value("rustc", &["-vV"])?;
	let host = version
		.lines()
		.find_map(|line| line.strip_prefix("host: "))
		.ok_or_else(|| Error::msg("rustc: missing host".into()))?;
	let sysroot = value("rustc", &["--print", "sysroot"])?;
	let objcopy = Path::new(sysroot.trim_end())
		.join("lib/rustlib")
		.join(host)
		.join("bin/llvm-objcopy");
	// Go refuses LLVM bitcode in a linked archive.
	run(command(repo, objcopy)?
		.args([
			"--remove-section=.llvmbc",
			"--remove-section=.llvmcmd",
			"--remove-section=__LLVM,__bitcode",
			"--remove-section=__LLVM,__cmdline",
			"target/export/moq/target/release/libmoq.a",
		])
		.arg(rt.join(lib)))?;
	fs::copy(ffi.join(main), dir.join("main.go"))?;
	fs::write(
		dir.join("go.mod"),
		"module moqtest\n\ngo 1.24\n\nrequire moq v0.0.0\n\nreplace moq => ./export\n",
	)?;
	fs::write(
		dir.join("go.work"),
		format!(
			"go 1.24\n\nuse (\n\t.\n\t./export\n\t{}\n)\n",
			ffi.join("runtime/go/std").display()
		),
	)?;
	Ok(())
}

pub fn std_install(repo: &Repo, driver: &Driver<'_>, dir: &str) -> Result<()> {
	let temp = tempfile::tempdir()?;
	run(export(repo, driver)?.arg("--std").arg(temp.path()))?;
	let dir = repo.root().join("ffi").join(dir);
	let std = dir.join("node_modules/@rust2/std");
	clear(&std)?;
	fs::create_dir_all(dir.join("node_modules/@rust2"))?;
	run(command(repo, "cp")?.arg("-R").arg(temp.path().join("web")).arg(std))?;
	fs::write(dir.join("package.json"), r#"{ "type": "module", "private": true }"#)?;
	Ok(())
}

pub fn node_program(repo: &Repo, driver: &Driver<'_>, dest: &str, script: &str) -> Result<()> {
	let dir = repo.root().join("ffi").join(dest);
	clear(&dir)?;
	fs::create_dir_all(&dir)?;
	// Stage the shipped package. For .js specifiers tsc otherwise prefers a
	// sibling .ts implementation to the .d.ts an installed caller sees.
	let binding = dir.join("node");
	fs::create_dir(&binding)?;
	for file in fs::read_dir(repo.root().join("ffi/target/export/moq/node"))? {
		let file = file?;
		let name = file.file_name();
		let path = file.path();
		if path.extension().is_some_and(|ext| ext == "ts") && !name.to_string_lossy().ends_with(".d.ts") {
			continue;
		}
		fs::copy(path, binding.join(name))?;
	}
	std_install(repo, driver, dest)?;
	fs::copy(repo.root().join("ffi").join(script), dir.join("main.ts"))?;
	fs::write(
		dir.join("tsconfig.json"),
		r#"{
		"compilerOptions": {
			"strict": true, "noEmit": true, "noUnusedLocals": true, "noUnusedParameters": true,
			"target": "es2024", "lib": ["es2024", "esnext.disposable", "dom"], "module": "nodenext",
			"moduleResolution": "nodenext", "verbatimModuleSyntax": true,
			"erasableSyntaxOnly": true, "types": []
		},
		"include": ["main.ts", "node/*.d.ts"]
	}"#,
	)?;
	Ok(())
}
