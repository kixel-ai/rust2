//! Compare the same declarations printed by tsc and isolated declaration emit.
use anyhow::{Result, ensure};
use oxc::{
	allocator::Allocator,
	ast::ast::{ImportDeclarationSpecifier, Statement},
	codegen::{Codegen, CodegenOptions, CommentOptions},
	parser::Parser,
	semantic::SemanticBuilder,
	span::SourceType,
};

#[cfg(test)]
mod test;

/// Print without comments or formatting differences, retaining module and type identity.
pub(super) fn canonical(source: &str) -> Result<String> {
	let arena = Allocator::default();
	let parsed = Parser::new(&arena, source, SourceType::d_ts()).parse();
	ensure!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
	let mut program = parsed.program;
	// Only generated type namespaces used exclusively in JSDoc disappear from tsc output.
	let scopes = SemanticBuilder::new().build(&program).semantic.into_scoping();
	program.body.retain(|stmt| {
		let Statement::ImportDeclaration(import) = stmt else {
			return true;
		};
		let Some(specifiers) = import.specifiers.as_deref() else {
			return true;
		};
		let [ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns)] = specifiers.as_slice() else {
			return true;
		};
		!(import.import_kind.is_type()
			&& ns.local.name.ends_with('$')
			&& scopes.get_resolved_reference_ids(ns.local.symbol_id()).is_empty()
			&& program.comments.iter().any(|c| {
				c.is_jsdoc()
					&& c.content_span()
						.source_text(source)
						.contains(&format!("{}.", ns.local.name))
			}))
	});
	// The binding rewrites relative module specifiers for Node, never string literal types.
	for stmt in &mut program.body {
		let spec = match stmt {
			Statement::ImportDeclaration(i) => Some(&mut i.source),
			Statement::ExportAllDeclaration(e) => Some(&mut e.source),
			Statement::ExportFromDeclaration(e) => Some(&mut e.source),
			_ => None,
		};
		if let Some(spec) = spec
			&& (spec.value.starts_with("./") || spec.value.starts_with("../"))
			&& let Some(name) = spec.value.as_str().and_then(|s| s.strip_suffix(".ts"))
		{
			spec.value = oxc::str::JSStr::from_str_in(&format!("{name}.js"), &&arena);
			spec.raw = None;
		}
	}
	Ok(Codegen::new()
		.with_options(CodegenOptions {
			comments: CommentOptions::disabled(),
			..Default::default()
		})
		.build(&program)
		.code)
}
