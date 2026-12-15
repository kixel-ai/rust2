use std::{fmt::Write, path::Path, time::Duration};

use anyhow::Result;

pub struct Suite {
	pub name: String,
	pub cases: Vec<Case>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Case {
	pub should_panic: bool,
	pub name: String,
	pub elapsed: Duration,
	pub verdict: Verdict,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum Verdict {
	Passed,
	Ignored,
	Failed(String),
}

fn escape(text: &str) -> String {
	text.chars()
		.filter(|&c| matches!(c, '\t' | '\r' | '\n' | ' '..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..))
		.collect::<String>()
		.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

pub fn write(path: &Path, suites: &[Suite]) -> Result<()> {
	let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n");
	for suite in suites {
		let name = escape(&suite.name);
		let failures = suite
			.cases
			.iter()
			.filter(|c| matches!(c.verdict, Verdict::Failed(_)))
			.count();
		let skipped = suite
			.cases
			.iter()
			.filter(|c| matches!(c.verdict, Verdict::Ignored))
			.count();
		writeln!(
			xml,
			r#"<testsuite name="{name}" tests="{}" failures="{failures}" skipped="{skipped}">"#,
			suite.cases.len()
		)?;
		for case in &suite.cases {
			write!(
				xml,
				r#"<testcase classname="{name}" name="{}" time="{}">"#,
				escape(&case.name),
				case.elapsed.as_secs_f64()
			)?;
			match &case.verdict {
				Verdict::Passed => {}
				Verdict::Ignored => xml.push_str("<skipped/>"),
				Verdict::Failed(why) => write!(
					xml,
					r#"<failure message="{}">{}</failure>"#,
					escape(why.lines().next().unwrap_or("failed")),
					escape(why)
				)?,
			}
			xml.push_str("</testcase>\n");
		}
		xml.push_str("</testsuite>\n");
	}
	xml.push_str("</testsuites>\n");
	std::fs::write(path, xml)?;
	Ok(())
}
