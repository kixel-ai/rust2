use std::{env, fs, path::Path, process::Command};

#[test]
fn selected_installation_without_current_directory_search() {
	let root = env::temp_dir().join(format!("Visual Studio {}", std::process::id()));
	let tools = root.join("Common7/Tools");
	let compiler = root.join("VC/bin");
	let sdk = root.join("Windows SDK");
	fs::create_dir_all(&tools).unwrap();
	fs::create_dir_all(&compiler).unwrap();
	fs::write(compiler.join("cl.exe"), "").unwrap();
	let script = tools.join("VsDevCmd.bat");
	let run = || {
		super::developer_shell(
			Command::new("cmd.exe")
				.current_dir(&tools)
				.env("NoDefaultCurrentDirectoryInExePath", "1")
				.env("PATH", "")
				.env_remove("WindowsSdkDir")
				.env("VSROOT", &root),
		)
	};
	fs::write(
		&script,
		r#"@echo off
set "PATH=%VSROOT%\VC\bin"
set "WindowsSdkDir=%VSROOT%\Windows SDK"
set "INCLUDE=%WindowsSdkDir%\include"
set "LIB=%WindowsSdkDir%\lib"
set "LIBPATH=%WindowsSdkDir%\metadata"
"#,
	)
	.unwrap();
	let selected = run().unwrap();
	assert_eq!(selected.cl, compiler.join("cl.exe"));
	assert_eq!(Path::new(&selected.include), sdk.join("include"));
	assert_eq!(Path::new(&selected.lib), sdk.join("lib"));
	assert_eq!(Path::new(&selected.libpath), sdk.join("metadata"));
	let setup = fs::read_to_string(&script).unwrap();
	fs::write(&script, format!("{setup}\r\nset WindowsSdkDir=\r\n")).unwrap();
	assert!(run().err().unwrap().to_string().contains("WindowsSdkDir"));
	fs::write(script, "@echo SDK unavailable 1>&2\r\n@exit /b 1\r\n").unwrap();
	let error = run().err().unwrap();
	fs::remove_dir_all(root).unwrap();
	assert!(error.to_string().contains("SDK unavailable"), "{error}");
}

#[test]
fn narrow_diagnostics_remain_readable() {
	assert_eq!(super::diagnostic(b"SDK failed"), "SDK failed");
}
