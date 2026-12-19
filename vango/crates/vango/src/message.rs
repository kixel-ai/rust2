//! Cargo's message protocol, applied after cache replay and link selection.
use std::{collections::HashMap, path::PathBuf, sync::Mutex};

use anyhow::{Result, bail};
use serde_json::{Value, json};
use vango_cache::Mounts;

use crate::{
	exec::{self, Built, Ctx, Origin},
	package::CrateType,
	unit::Mode,
};

/// A single comma-separated Cargo option.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum OptionName {
	Human,
	Short,
	Json,
	JsonDiagnosticRenderedAnsi,
	JsonDiagnosticShort,
	JsonRenderDiagnostics,
}

#[derive(Default, Clone, Copy)]
pub enum Format {
	#[default]
	Human,
	Short,
	Json {
		ansi: bool,
		short: bool,
		render: bool,
	},
}

impl Format {
	pub fn parse(options: &[OptionName]) -> Result<Self> {
		use OptionName::*;
		let modifiers = match options {
			[] | [Human] => return Ok(Self::Human),
			[Short] => return Ok(Self::Short),
			[Json, rest @ ..] => rest,
			other => other,
		};
		let mut ansi = false;
		let mut short = false;
		let mut render = false;
		for option in modifiers {
			match option {
				JsonDiagnosticRenderedAnsi => ansi = true,
				JsonDiagnosticShort => short = true,
				JsonRenderDiagnostics => render = true,
				Human | Short | Json => bail!("cannot specify two kinds of `message-format` arguments"),
			}
		}
		Ok(Self::Json { ansi, short, render })
	}

	pub(crate) fn buffered(self) -> bool {
		matches!(self, Self::Json { render: false, .. })
	}
	fn json(self) -> bool {
		matches!(self, Self::Json { .. })
	}
}

/// Only the final schedule can publish messages. A splice retry discards the previous pass.
#[derive(Default)]
pub(crate) struct Messages(Mutex<HashMap<usize, Vec<Value>>>);

impl crate::Session {
	pub(crate) fn diagnostic_format(&self) -> Format {
		if matches!(self.build, crate::Build::Instrumented(_)) {
			Format::Human
		} else {
			self.message_format
		}
	}
	pub(crate) fn messages_enabled(&self) -> bool {
		self.diagnostic_format().json()
	}
}

impl Ctx<'_> {
	pub(crate) fn replay(&self, index: usize, diagnostics: &[u8], mounts: Option<&Mounts>) -> Result<bool> {
		for line in String::from_utf8_lossy(diagnostics).lines() {
			self.render(index, line, mounts);
		}
		exec::warned(diagnostics)
	}

	pub(crate) fn render(&self, index: usize, line: &str, mounts: Option<&Mounts>) -> Option<PathBuf> {
		let mut host = Vec::new();
		let line = if let Some(mounts) = mounts {
			mounts.rewrite(line.as_bytes(), &mut host, false);
			std::str::from_utf8(&host).unwrap_or(line)
		} else {
			line
		};
		let Ok(mut msg @ Value::Object(_)) = serde_json::from_str::<Value>(line) else {
			eprintln!("{line}");
			return None;
		};
		match msg["$message_type"].as_str() {
			Some("artifact") => return msg["artifact"].as_str().map(PathBuf::from),
			Some("diagnostic") | None => {}
			_ => return None,
		}
		let rendered = msg["rendered"].as_str()?;
		let format = self.session.diagnostic_format();
		if matches!(format, Format::Human) {
			eprint!("{rendered}");
			return None;
		}
		let message = msg["message"].as_str()?;
		if (msg["level"] == "failure-note" && matches!(format, Format::Short | Format::Json { short: true, .. }))
			|| msg["spans"].as_array().is_some_and(Vec::is_empty)
				&& (message.starts_with("aborting due to ")
					|| message.ends_with(" warning emitted")
					|| message.ends_with(" warnings emitted"))
		{
			return None;
		}
		let text = if matches!(format, Format::Short | Format::Json { short: true, .. }) {
			short(&msg)
		} else if matches!(format, Format::Json { ansi: true, .. }) {
			rendered.to_owned()
		} else {
			plain(rendered)
		};
		if format.buffered() {
			msg["rendered"] = text.into();
			self.messages
				.0
				.lock()
				.expect("message lock poisoned")
				.entry(index)
				.or_default()
				.push(msg);
		} else {
			eprint!("{text}");
		}
		None
	}

	pub(crate) fn emit<'a>(
		&self,
		built: impl Fn(usize) -> Option<&'a Built>,

		published: &HashMap<usize, Vec<PathBuf>>,
	) {
		if !self.session.messages_enabled() {
			return;
		}
		let mut messages = self.messages.0.lock().expect("message lock poisoned");

		for (index, unit) in self.session.graph.units.iter().enumerate() {
			let package = self.session.workspace.package(&unit.package);
			let envelope = |mut record: Value| {
				record["package_id"] = json!(unit.package.repr);
				record["manifest_path"] = json!(package.manifest_path);
				record["target"] = json!(unit.target);
				println!("{record}");
			};
			for message in messages.remove(&index).unwrap_or_default() {
				envelope(json!({"reason":"compiler-message","message":message}));
			}
			let Some(output) = built(index) else { continue };
			if let Some(script) = &output.script {
				let d = &script.directives;
				println!(
					"{}",
					json!({
					"reason":"build-script-executed",
					"package_id":unit.package.repr,
					"linked_libs":d.link_libs,
					"linked_paths":d.link_search,
					"cfgs":d.cfgs,
					"env":d.env,
					"out_dir":script.out_dir,
					})
				);
				continue;
			}
			if unit.mode == Mode::Doctest || (unit.mode == Mode::Test && !published.contains_key(&index)) {
				continue;
			}
			let platform = self.session.toolchain.platform(unit.kind);
			let mut files = published.get(&index).cloned().unwrap_or_default();
			if unit.mode != Mode::Test {
				if files.is_empty() && unit.mode == Mode::Build {
					if unit.target.crate_types.contains(&CrateType::Bin) {
						files.extend(platform.find_exe(&output.files).cloned());
					} else {
						for ty in &unit.target.crate_types {
							for (_, suffix) in platform.lib_files(*ty) {
								files.extend(
									output
										.files
										.iter()
										.filter(|p| {
											p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(suffix))
										})
										.cloned(),
								);
							}
						}
					}
				}
				files.extend(
					output
						.files
						.iter()
						.filter(|p| p.extension().is_some_and(|e| e == "rmeta"))
						.cloned(),
				);
			}
			let executable = if unit.is_custom_build() {
				None
			} else {
				platform.find_exe(&files)
			};
			let profile = &unit.profile;
			envelope(json!({
			"reason":"compiler-artifact",
			"profile":{
			"opt_level":profile.opt_level,
			"debuginfo":exec::debuginfo(unit),
			"debug_assertions":profile.debug_assertions,
			"overflow_checks":profile.overflow_checks,
			"test":matches!(unit.mode,Mode::Test|Mode::CheckTest),
			},
			"features":unit.features,
			"filenames":files,
			"executable":executable,
			"fresh":matches!(output.origin,Origin::Fresh|Origin::Kept|Origin::Cache(_)),
			}));
		}
	}
}

// rustc emits SGR sequences even for a cache entry consumed without color.
fn plain(rendered: &str) -> String {
	let mut text = String::new();
	let mut rest = rendered;
	while let Some((before, after)) = rest.split_once("\x1b[") {
		let Some((_, tail)) = after.split_once('m') else { break };
		text.push_str(before);
		rest = tail;
	}
	text.push_str(rest);
	text
}

fn short(msg: &Value) -> String {
	use std::fmt::Write;
	let mut out = String::new();
	let primary = msg["spans"]
		.as_array()
		.and_then(|spans| spans.iter().find(|s| s["is_primary"] == true));
	if let Some(span) = primary {
		write!(
			out,
			"{}:{}:{}: ",
			span["file_name"].as_str().unwrap_or_default(),
			span["line_start"],
			span["column_start"]
		)
		.unwrap();
	}
	out.push_str(msg["level"].as_str().unwrap_or_default());
	if let Some(code) = msg["code"]["code"].as_str().filter(|code| code.starts_with('E')) {
		write!(out, "[{code}]").unwrap();
	}
	write!(out, ": {}", msg["message"].as_str().unwrap_or_default()).unwrap();
	if let Some(label) = primary.and_then(|span| span["label"].as_str()) {
		write!(out, ": {label}").unwrap();
	}
	for child in msg["children"]
		.as_array()
		.into_iter()
		.flatten()
		.filter(|c| c["level"] == "help")
	{
		write!(out, ": help: {}", child["message"].as_str().unwrap_or_default()).unwrap();
		if let Some(replacement) = child["spans"][0]["suggested_replacement"].as_str() {
			write!(out, ": `{replacement}`").unwrap();
		}
	}
	out.push('\n');
	out
}
