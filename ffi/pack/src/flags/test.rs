use super::*;

const USAGE: &str = "sizes --title TITLE [--registry NAME] PATH...";

fn args(args: &[&str]) -> Vec<String> {
	args.iter().map(|arg| arg.to_string()).collect()
}

#[test]
fn splits_flags_from_paths() {
	let args = args(&["--title", "Wheels", "a.whl", "--registry=", "b.whl"]);
	let flags = Flags::parse(USAGE, &args).unwrap();
	assert_eq!(flags.need("--title").unwrap(), "Wheels");
	assert_eq!(flags.get("--registry"), Some(""));
	assert_eq!(flags.rest, ["a.whl", "b.whl"]);
	assert!(flags.only().is_err());
}

#[test]
fn refuses_what_the_usage_lacks() {
	for (given, error) in [
		(&["--titel", "x"][..], "unknown flag --titel"),
		(&["--title"], "--title needs a value"),
		(&["--title", "--registry", "npm"], "--title needs a value"),
		(&["--title=a", "--title=b"], "--title is given twice"),
	] {
		let given = args(given);
		let refused = Flags::parse(USAGE, &given).err().unwrap().to_string();
		assert!(refused.starts_with(error), "{refused}");
	}
	assert!(Flags::parse(USAGE, &[]).unwrap().need("--title").is_err());
}
