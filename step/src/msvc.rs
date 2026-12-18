//! The native compiler and SDK that Visual Studio selects for x64.

use std::env;
use std::io::{self, Error};
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

/// The tools and search paths used by cl and link, including in a cleared environment.
pub struct Msvc {
	/// Absolute path to cl.exe.
	pub cl: PathBuf,
	/// Executable search path.
	pub path: String,
	/// Header search path.
	pub include: String,
	/// Library search path.
	pub lib: String,
	/// Metadata search path.
	pub libpath: String,
}

impl Msvc {
	/// Install the developer shell's paths on a child.
	pub fn configure(&self, cmd: &mut Command) {
		cmd.env("PATH", &self.path)
			.env("INCLUDE", &self.include)
			.env("LIB", &self.lib)
			.env("LIBPATH", &self.libpath);
	}
}

/// Use the caller's compiler or developer shell before discovering an installation.
pub fn cxx() -> io::Result<Command> {
	if let Some(cxx) = env::var_os("CXX").filter(|s| !s.is_empty()) {
		return Ok(Command::new(cxx));
	}
	if !cfg!(target_env = "msvc") {
		return Ok(Command::new("c++"));
	}
	cl()
}

/// Run cl from the active developer prompt or discover the x64 toolchain.
pub fn cl() -> io::Result<Command> {
	if ["INCLUDE", "LIB"]
		.iter()
		.all(|name| env::var_os(name).is_some_and(|s| !s.is_empty()))
	{
		return Ok(Command::new("cl"));
	}
	let tools = msvc()?;
	let mut cmd = Command::new(&tools.cl);
	tools.configure(&mut cmd);
	Ok(cmd)
}

/// Discover the x64 toolchain even when a test needs a fresh developer environment.
pub fn msvc() -> io::Result<&'static Msvc> {
	static TOOLS: OnceLock<io::Result<Msvc>> = OnceLock::new();
	TOOLS
		.get_or_init(discover)
		.as_ref()
		.map_err(|e| Error::new(e.kind(), e.to_string()))
}

fn discover() -> io::Result<Msvc> {
	let programs = env::var_os("ProgramFiles(x86)").ok_or_else(|| Error::other("missing ProgramFiles(x86)"))?;
	let vswhere = PathBuf::from(programs).join(r"Microsoft Visual Studio\Installer\vswhere.exe");
	let vs = Command::new(vswhere)
		.args([
			"-utf8",
			"-latest",
			"-products",
			"*",
			"-requires",
			"Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
			"-property",
			"installationPath",
		])
		.output()?;
	let dir = String::from_utf8(vs.stdout).map_err(Error::other)?;
	if !vs.status.success() || dir.trim().is_empty() {
		return Err(Error::other(
			"Install Visual Studio or Build Tools with the MSVC x64/x86 tools and a Windows SDK",
		));
	}
	developer_shell(Command::new("cmd.exe").current_dir(PathBuf::from(dir.trim()).join("Common7/Tools")))
}

fn developer_shell(cmd: &mut Command) -> io::Result<Msvc> {
	// Only fixed arguments reach cmd. /u makes the built-in set emit UTF-16LE even for
	// installations and user directories outside the current code page.
	let output = cmd
		.args([
			"/d",
			"/u",
			"/c",
			"call",
			r".\VsDevCmd.bat",
			"-arch=amd64",
			"-host_arch=amd64",
			">nul",
			"&&",
			"set",
		])
		.output()?;
	if !output.status.success() {
		return Err(Error::other(format!("VsDevCmd failed: {}", diagnostic(&output.stderr))));
	}
	let settings = utf16(&output.stdout)?;
	let get = |key: &str| {
		settings
			.lines()
			.filter_map(|line| line.split_once('='))
			.find(|(name, value)| name.eq_ignore_ascii_case(key) && !value.is_empty())
			.map(|(_, value)| value.to_owned())
			.ok_or_else(|| Error::other(format!("VsDevCmd did not set {key}")))
	};
	get("WindowsSdkDir")?;
	let path = get("PATH")?;
	let cl = env::split_paths(&path)
		.map(|dir| dir.join("cl.exe"))
		.find(|cl| cl.is_file())
		.ok_or_else(|| Error::other("VsDevCmd did not provide cl.exe"))?;
	Ok(Msvc {
		cl,
		path,
		include: get("INCLUDE")?,
		lib: get("LIB")?,
		libpath: get("LIBPATH")?,
	})
}

fn utf16(bytes: &[u8]) -> io::Result<String> {
	let (pairs, tail) = bytes.as_chunks::<2>();
	if !tail.is_empty() {
		return Err(Error::other("VsDevCmd emitted truncated UTF-16"));
	}
	let units = pairs.iter().copied().map(u16::from_le_bytes).collect::<Vec<_>>();
	String::from_utf16(&units).map_err(Error::other)
}

// External tools launched by the script can still write narrow diagnostics under cmd /u.
fn diagnostic(bytes: &[u8]) -> String {
	if (bytes.contains(&0) || std::str::from_utf8(bytes).is_err())
		&& let Ok(message) = utf16(bytes)
	{
		return message;
	}
	String::from_utf8_lossy(bytes).replace('\0', "")
}

#[cfg(all(test, windows))]
mod test;
