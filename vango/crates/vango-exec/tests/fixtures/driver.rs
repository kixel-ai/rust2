use std::{env, fs, io, path::Path, process::Command};

fn main() {
	if env::args().len() > 1 {
		let config = if env::args().any(|arg| arg == "local.c") {
			fs::File::open("/dev/null").unwrap();
			"../config"
		} else {
			"config"
		};
		match fs::read_to_string(config) {
			Ok(value) => print!("{value}"),
			Err(error) if error.kind() == io::ErrorKind::NotFound => println!("missing"),
			Err(error) => panic!("{error}"),
		}
		return;
	}
	println!("cargo:rerun-if-changed=probe.c");
	println!("cargo:rerun-if-env-changed=QUERY");
	let value = Path::new(&env::var_os("OUT_DIR").unwrap()).join("value");
	let status = Command::new(env::var_os("CC").unwrap())
		.args(env::var("QUERY").unwrap().split_whitespace())
		.stdout(fs::File::create(value).unwrap())
		.status()
		.unwrap();
	assert!(status.success());
}
