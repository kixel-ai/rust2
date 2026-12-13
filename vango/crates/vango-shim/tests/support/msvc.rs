use std::{process::Command, sync::OnceLock};

/// `cl.exe` and the variables of its developer shell: `PATH`, `INCLUDE`, `LIB`, and `LIBPATH`.
pub fn msvc() -> &'static [String; 5] {
	static MSVC: OnceLock<[String; 5]> = OnceLock::new();
	MSVC.get_or_init(|| {
		let output = Command::new("powershell.exe")
			.args(["-NoProfile", "-NonInteractive", "-Command"])
			.arg(include_str!("../../../../../ffi/msvc.ps1"))
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		String::from_utf8(output.stdout)
			.unwrap()
			.lines()
			.map(str::to_owned)
			.collect::<Vec<_>>()
			.try_into()
			.expect("MSVC discovery prints the compiler and four variables")
	})
}
