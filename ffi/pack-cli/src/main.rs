mod package;
mod surface;

fn main() -> anyhow::Result<()> {
	let args = std::env::args().skip(1).collect::<Vec<_>>();
	match args.as_slice() {
		[cmd, args @ ..] if cmd == "surface" => surface::run(args),
		[cmd, args @ ..] if cmd == "package" => package::run(args),
		_ => anyhow::bail!("usage: rust2-pack surface [--check] FIXTURE EXPORT [STD] | package CONSUMER NAME WEB STD"),
	}
}
