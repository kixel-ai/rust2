//! A command's `--flag VALUE` options and the paths beside them.

use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

#[cfg(test)]
mod test;

pub(super) struct Flags<'a> {
	usage: &'static str,
	values: BTreeMap<&'a str, &'a str>,
	/// The arguments that are no flag's.
	pub rest: Vec<&'a str>,
}

impl<'a> Flags<'a> {
	/// Split `args`, refusing a flag `usage` doesn't show, or one without a value.
	pub fn parse(usage: &'static str, args: &'a [String]) -> Result<Self> {
		let (mut values, mut rest) = (BTreeMap::new(), Vec::new());
		let mut args = args.iter().map(String::as_str);
		while let Some(arg) = args.next() {
			if !arg.starts_with("--") {
				rest.push(arg);
				continue;
			}
			let (name, value) = match arg.split_once('=') {
				Some((name, value)) => (name, Some(value)),
				None => (arg, args.next().filter(|value| !value.starts_with("--"))),
			};
			let known = usage.split([' ', '[', ']']).any(|word| word == name);
			ensure!(known, "unknown flag {name}\nusage: rust2-pack {usage}");
			let value = value.with_context(|| format!("{name} needs a value\nusage: rust2-pack {usage}"))?;
			ensure!(
				values.insert(name, value).is_none(),
				"{name} is given twice\nusage: rust2-pack {usage}"
			);
		}
		Ok(Self { usage, values, rest })
	}

	pub fn get(&self, name: &str) -> Option<&'a str> {
		self.values.get(name).copied()
	}

	pub fn need(&self, name: &str) -> Result<&'a str> {
		self.get(name)
			.with_context(|| format!("missing {name}\nusage: rust2-pack {}", self.usage))
	}

	/// Fail if an argument belongs to no flag.
	pub fn only(self) -> Result<Self> {
		ensure!(
			self.rest.is_empty(),
			"unexpected {:?}\nusage: rust2-pack {}",
			self.rest,
			self.usage
		);
		Ok(self)
	}
}
