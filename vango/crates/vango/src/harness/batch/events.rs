//! Private stream from the test adapter. A partial frame cannot renew a deadline.
use super::*;

pub(super) struct Events<'a> {
	file: std::fs::File,
	pending: Vec<u8>,
	pub missing: HashSet<&'a str>,
	pub active: Option<&'a str>,
	pub since: Instant,
	warned: bool,
	pub part: Part,
}

struct Frame<'a> {
	tag: u8,
	panic: bool,
	/// Time since the case started, on the test process's clock.
	elapsed: Duration,
	name: &'a [u8],
	detail: &'a [u8],
}

fn number(input: &mut &[u8]) -> Option<u64> {
	Some(u64::from_le_bytes(input.split_off(..8)?.try_into().ok()?))
}

fn field<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
	let n = number(input)?;
	input.split_off(..usize::try_from(n).ok()?)
}

fn frame<'a>(input: &mut &'a [u8]) -> Option<Frame<'a>> {
	let [tag, panic]: [u8; 2] = input.split_off(..2)?.try_into().ok()?;
	Some(Frame {
		tag,
		panic: panic != 0,
		elapsed: Duration::from_nanos(number(input)?),
		name: field(input)?,
		detail: field(input)?,
	})
}

impl<'a> Events<'a> {
	pub fn new(file: std::fs::File, names: &'a [String]) -> Self {
		Self {
			file,
			pending: vec![],
			missing: names.iter().map(String::as_str).collect(),
			active: None,
			since: Instant::now(),
			warned: false,
			part: Part::default(),
		}
	}

	/// Read the new events, writing one `SLOW` line to `warnings` per case that takes `slow` or
	/// longer: while it runs, or on its completion if we were not awake to see it run.
	pub fn observe(&mut self, label: &str, slow: Duration, warnings: &mut impl Write) -> io::Result<bool> {
		let file = &mut self.file;
		let available = file.metadata()?.len().saturating_sub(file.stream_position()?);
		file.take(available).read_to_end(&mut self.pending)?;
		let before = self.missing.len();
		let mut bytes = self.pending.as_slice();
		let mut consumed = 0;
		while let Some(Frame {
			tag,
			panic,
			elapsed,
			name,
			detail,
		}) = frame(&mut bytes)
		{
			let invalid = || io::Error::other("invalid Vango test event");
			let name = std::str::from_utf8(name).map_err(io::Error::other)?;
			let name = *self.missing.get(name).ok_or_else(invalid)?;
			consumed = self.pending.len() - bytes.len();
			if tag == b'S' && self.active.is_none() {
				self.active = Some(name);
				self.since = Instant::now();
				self.warned = false;
				continue;
			}
			if self.active.take() != Some(name) {
				return Err(invalid());
			}
			if !self.warned && elapsed >= slow {
				writeln!(warnings, "SLOW [{slow:?}] {label} {name}")?;
			}
			let detail = String::from_utf8_lossy(detail);
			let (verdict, status) = match tag {
				b'P' => {
					if !detail.is_empty() {
						self.part
							.extra
							.push_str(&format!("\n---- {name} stdout ----\n{detail}\n"));
					}
					(Verdict::Passed, "ok".into())
				}
				b'I' => (
					Verdict::Ignored,
					if detail.is_empty() {
						"ignored".into()
					} else {
						format!("ignored: {detail}")
					},
				),
				b'F' => (
					Verdict::Failed(format!("failed\n{}", detail.trim_end())),
					"failed".into(),
				),
				_ => return Err(invalid()),
			};
			self.part
				.records
				.insert(name.into(), format!("{status} {name}\n").into_bytes());
			self.part.run.cases.push(Case {
				name: name.into(),
				should_panic: panic,
				elapsed,
				verdict,
			});
			self.since = Instant::now();
			self.missing.remove(name);
		}
		self.pending.drain(..consumed);
		if let Some(name) = self.active
			&& !self.warned
			&& self.since.elapsed() >= slow
		{
			writeln!(warnings, "SLOW [{slow:?}] {label} {name}")?;
			self.warned = true;
		}
		Ok(before != self.missing.len())
	}
}
