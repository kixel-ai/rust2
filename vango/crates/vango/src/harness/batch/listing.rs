//! Filter a complete discovery snapshot without passing the selected names on argv.
use super::*;
#[cfg(test)]
mod test;
use anyhow::ensure;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Format {
	Pretty,
	Terse,
	Json,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Kind {
	Test,
	Benchmark,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
	#[serde(rename = "type")]
	kind: Kind,
	name: String,
	ignore: bool,
	ignore_message: String,
	source_path: String,
	start_line: u64,
	start_col: u64,
	end_line: u64,
	end_col: u64,
	event: Event,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Event {
	Discovered,
}

pub(super) fn decode(mut bytes: &[u8]) -> Result<Vec<Record>> {
	fn number(bytes: &mut &[u8]) -> Result<u64> {
		Ok(u64::from_le_bytes(
			bytes.split_off(..8).context("short discovery number")?.try_into()?,
		))
	}
	fn field(bytes: &mut &[u8]) -> Result<String> {
		let n = usize::try_from(number(bytes)?)?;
		Ok(std::str::from_utf8(bytes.split_off(..n).context("short discovery field")?)?.to_owned())
	}
	let mut records = Vec::new();
	while bytes != b"E" {
		let Some([b'D', bench @ 0..=1, ignore @ 0..=1, message @ 0..=1]) = bytes.split_off(..4) else {
			anyhow::bail!("invalid or incomplete adapter discovery");
		};
		let (kind, ignore, message) = (
			if *bench == 1 { Kind::Benchmark } else { Kind::Test },
			*ignore == 1,
			*message == 1,
		);
		let name = field(&mut bytes)?;
		let source_path = field(&mut bytes)?;
		let reason = message.then(|| field(&mut bytes)).transpose()?;
		records.push(Record {
			kind,
			name,
			ignore,
			ignore_message: reason.unwrap_or_default(),
			source_path,
			start_line: number(&mut bytes)?,
			start_col: number(&mut bytes)?,
			end_line: number(&mut bytes)?,
			end_col: number(&mut bytes)?,
			event: Event::Discovered,
		});
	}
	Ok(records)
}

// Rust 1.98 interpolates only ignore_message verbatim. Prefer valid JSON:
// raw text resembling a legal JSON escape is indistinguishable from fixed output.
fn next_record(input: &mut &str, ignored: bool) -> Result<Record> {
	let (line, rest) = input.split_once('\n').context("missing discovery record")?;
	match serde_json::from_str(line) {
		Ok(record) => {
			*input = rest;
			return Ok(record);
		}
		Err(error) if error.is_data() || serde_json::from_str::<serde_json::Value>(line).is_ok() => {
			return Err(error.into());
		}
		Err(_) => {}
	}
	ensure!(ignored, "malformed non-ignored test");
	let (prefix, body) = input
		.split_once(r#" "ignore_message": ""#)
		.context("missing ignore message")?;
	ensure!(!prefix.contains('\n'), "invalid discovery prefix");
	// The first location delimiter must finish this record. Never search past
	// a malformed suffix for another candidate in a later record.
	let (reason, suffix) = body
		.split_once(r#"", "source_path": "#)
		.context("missing discovery location")?;
	let (location, rest) = suffix.split_once('\n').context("incomplete discovery location")?;
	let repaired = format!(
		r#"{prefix} "ignore_message": {}, "source_path": {location}"#,
		serde_json::to_string(reason)?
	);
	*input = rest;
	Ok(serde_json::from_str(&repaired)?)
}

fn footer(total: usize, benchmarks: usize, ignored: usize) -> serde_json::Value {
	json!({"type":"suite","event":"completed","total":total,"tests":total-benchmarks,"benchmarks":benchmarks,"ignored":ignored})
}

pub(super) fn stock(
	output: &[u8],
	inventory: &[String],
	ignored: &HashSet<String>,
	format: Format,
) -> Result<Vec<Record>> {
	let mut input = std::str::from_utf8(output)?;
	let mut records = Vec::new();
	if format == Format::Json {
		let (header, rest) = input.split_once('\n').context("missing discovery header")?;
		ensure!(
			serde_json::from_str::<serde_json::Value>(header)? == json!({"type":"suite","event":"discovery"}),
			"invalid discovery header"
		);
		input = rest;
		let mut benchmarks = 0;
		let mut count = 0;
		for name in inventory {
			let mut record = next_record(&mut input, ignored.contains(name))?;
			ensure!(record.name == *name, "libtest listing changed during selection");
			benchmarks += usize::from(record.kind == Kind::Benchmark);
			count += usize::from(record.ignore);
			record.ignore = ignored.contains(name);
			records.push(record);
		}
		ensure!(
			serde_json::from_str::<serde_json::Value>(input)? == footer(records.len(), benchmarks, count),
			"invalid discovery completion"
		);
	} else {
		for line in input.lines() {
			let Some((name, kind @ ("test" | "benchmark"))) = line.rsplit_once(": ") else {
				continue;
			};
			ensure!(
				inventory.get(records.len()).is_some_and(|n| n == name),
				"libtest listing changed during selection"
			);
			records.push(Record {
				kind: if kind == "test" { Kind::Test } else { Kind::Benchmark },
				name: name.into(),
				ignore: ignored.contains(name),
				ignore_message: String::new(),
				source_path: String::new(),
				start_line: 0,
				start_col: 0,
				end_line: 0,
				end_col: 0,
				event: Event::Discovered,
			});
		}
		ensure!(inventory.len() == records.len(), "missing libtest cases");
	}
	Ok(records)
}

pub(super) fn publish(
	records: Vec<Record>,
	selection: &super::super::filter::Selection,
	run_ignored: bool,
	format: Format,
	stdout: &mut Vec<u8>,
) -> Result<()> {
	let mut names = Vec::new();
	let mut ignored = HashSet::new();
	let mut seen = HashSet::new();
	for r in &records {
		ensure!(seen.insert(&r.name), "duplicate libtest case {}", r.name);
		if r.ignore {
			ignored.insert(r.name.clone());
			if !run_ignored {
				continue;
			}
		}
		names.push(r.name.clone());
	}
	selection.apply(&mut names, &ignored);
	let selected: HashSet<_> = names.into_iter().collect();
	let mut benchmarks = 0;
	let mut count = 0;
	if format == Format::Json {
		writeln!(stdout, "{}", json!({"type":"suite","event":"discovery"}))?;
	}
	for r in records.iter().filter(|r| selected.contains(&r.name)) {
		benchmarks += usize::from(r.kind == Kind::Benchmark);
		count += usize::from(r.ignore);
		if format == Format::Json {
			serde_json::to_writer(&mut *stdout, r)?;
			writeln!(stdout)?;
		} else {
			writeln!(
				stdout,
				"{}: {}",
				r.name,
				if r.kind == Kind::Test { "test" } else { "benchmark" }
			)?;
		}
	}
	let total = selected.len();
	if format == Format::Json {
		writeln!(stdout, "{}", footer(total, benchmarks, count))?;
	}
	if format == Format::Pretty {
		if total != 0 {
			writeln!(stdout)?;
		}
		let tests = total - benchmarks;
		let plural = |n| if n == 1 { "" } else { "s" };
		writeln!(
			stdout,
			"{tests} test{}, {benchmarks} benchmark{}",
			plural(tests),
			plural(benchmarks)
		)?;
	}
	Ok(())
}
