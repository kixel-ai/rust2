//! Doc links as rustc's resolver reads them, which collection resolves through its
//! resolutions before [`rust2_ir::doc::canonical`] writes each into the canonical form.

/// What a doc comment links to, by the namespace its disambiguator or suffix names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ns {
	Type,
	Value,
	/// A value that `field@` says is a field, not a method of its name.
	Field,
	Macro,
}

/// A link's path as rustc's resolver caches it, and the namespace it names, if any: rustc's
/// `preprocess_link`, which must agree with it, since its resolutions are looked up by it.
pub(crate) fn preprocess(dest: &str) -> (String, Option<Ns>) {
	let link = dest.replace('`', "");
	let link = link.split('#').next().unwrap_or("").trim();
	let (ns, link) = match link.split_once('@') {
		Some((kind, rest)) => (disambiguator(kind), rest),
		None => (None, link),
	};
	let suffixed = |suffix: &str| link.ends_with(suffix);
	let ns = ns.or(match () {
		_ if suffixed("()") => Some(Ns::Value),
		_ if suffixed("!") || suffixed("!{}") || suffixed("![]") || suffixed("!()") => Some(Ns::Macro),
		_ => None,
	});
	let link = link.strip_suffix("()").unwrap_or(link);
	let link = link.strip_suffix("{}").unwrap_or(link);
	let link = link.strip_suffix("[]").unwrap_or(link);
	let link = match link {
		"!" => link,
		_ => link.strip_suffix('!').unwrap_or(link),
	};
	let link = link.trim();
	let path = rustc_resolve::rustdoc::strip_generics_from_path(link).map_or_else(|_| link.to_string(), String::from);
	(path, ns)
}

/// The namespace a rustdoc disambiguator such as `struct` or `fn` names.
fn disambiguator(kind: &str) -> Option<Ns> {
	match kind {
		"struct" | "enum" | "trait" | "union" | "mod" | "module" | "type" | "tyalias" | "typealias" | "prim"
		| "primitive" => Some(Ns::Type),
		"fn" | "function" | "method" | "tymethod" | "const" | "constant" | "static" | "value" | "variant" => {
			Some(Ns::Value)
		}
		"field" => Some(Ns::Field),
		"macro" | "derive" | "attr" => Some(Ns::Macro),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use rust2_ir::doc::canonical;
	use rustc_resolve::rustdoc::pulldown_cmark as rustc;

	use super::*;

	/// Resolves `Self::*` and `Error::*` under `moq::Track`, and nothing else.
	fn resolve(dest: &str) -> Option<String> {
		let (path, _) = preprocess(dest);
		match path.split_once("::") {
			Some(("Self", rest)) => Some(format!("moq::Track::{rest}")),
			Some(("Error", rest)) => Some(format!("moq::Error::{rest}")),
			_ if path == "Track" => Some("moq::Track".to_string()),
			_ => None,
		}
	}

	#[test]
	fn links_resolve() {
		let docs = "Call [`Self::abort`] or [the close](Self::close()) on [`Track`], else [`Vec`].\n\n\
			See [its docs](https://example.com) and [`Error::Timeout`][timeout], not [rustdoc](struct.Track.html).\n\n\
			[timeout]: Error::Timeout";
		assert_eq!(
			canonical(docs, resolve),
			"Call [`Self::abort`](rust2:moq::Track::abort) or [the close](rust2-text:moq::Track::close) on [`Track`](rust2:moq::Track), else `Vec`.\n\n\
			See [its docs](https://example.com) and [`Error::Timeout`](rust2:moq::Error::Timeout), not rustdoc."
		);
	}

	/// rust2-ir parses docs as rustc does: with rustdoc's options, its doc link rule, and the
	/// pulldown-cmark release rustc vendors, whose events agree on every construct docs use.
	#[test]
	fn docs_parse_as_rustc_parses_them() {
		assert_eq!(
			rust2_ir::doc::options().bits(),
			rustc_resolve::rustdoc::main_body_opts().bits()
		);
		use rust2_ir::doc::pulldown_cmark::LinkType as Ours;
		use rustc::LinkType as Theirs;
		for (ours, theirs) in [
			(Ours::Inline, Theirs::Inline),
			(Ours::Reference, Theirs::Reference),
			(Ours::ReferenceUnknown, Theirs::ReferenceUnknown),
			(Ours::Collapsed, Theirs::Collapsed),
			(Ours::CollapsedUnknown, Theirs::CollapsedUnknown),
			(Ours::Shortcut, Theirs::Shortcut),
			(Ours::ShortcutUnknown, Theirs::ShortcutUnknown),
			(Ours::Autolink, Theirs::Autolink),
			(Ours::Email, Theirs::Email),
		] {
			assert_eq!(
				rust2_ir::doc::may_be_doc_link(ours),
				rustc_resolve::rustdoc::may_be_doc_link(theirs),
				"{ours:?}"
			);
		}
		let docs = [
			"Plain text, with \"quotes\" -- and dashes... and 'apostrophes'.",
			"# Heading\n\nText.\n\n## Sub\n\n- [ ] task\n- [x] done\n\n1. one\n2. two",
			"| a | b |\n| --- | :-: |\n| `c` | ~~d~~ |",
			"A footnote[^1].\n\n[^1]: The note.",
			"[`Self::abort`] and [link](Self::close()), [`x`][y], [z][], <https://a.b>, <me@a.b>.\n\n[y]: Error::X",
			"![image][img] and ![`alt`](a.png \"title\")\n\n[img]: <a\\>b.png> \"t\"",
			"```\nlet x = 1;\n```\n\n```text,no_run\nok\n```\n\n    indented();\n\n> quote\n\n<div>html</div>",
			"Line  \nbreak\\\nand *em* **strong** `code` [broken] [also broken][nowhere].",
			// Reference labels fold case as rustc's unicase release does.
			"[manual][\u{fb03}]\n\n[iff]: https://a.example/iff\n[ffi]: https://a.example/ffi",
		];
		for text in docs {
			let ours: Vec<String> = rust2_ir::doc::pulldown_cmark::Parser::new_ext(text, rust2_ir::doc::options())
				.into_offset_iter()
				.map(|event| format!("{event:?}"))
				.collect();
			let theirs: Vec<String> = rustc::Parser::new_ext(text, rustc_resolve::rustdoc::main_body_opts())
				.into_offset_iter()
				.map(|event| format!("{event:?}"))
				.collect();
			assert_eq!(ours, theirs, "{text}");
		}
	}
}
