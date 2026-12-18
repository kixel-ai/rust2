//! The type-checking view of the generated Python modules.
use super::{files, joined, relative};
use anyhow::{Result, bail};
use ruff_python_ast::{
	Expr, Stmt, StmtAnnAssign,
	visitor::{self, Visitor},
};
use ruff_python_codegen::{Generator, Indentation, Mode};
use std::{collections::HashSet, path::Path};

/// Read the public declarations from the rendered export.
pub fn render(export: &Path) -> Result<String> {
	let root = export.join("python");
	let mut paths = files(&root, "py")?;
	paths.extend(files(&root.join("rust2_std"), "py")?);
	joined(paths, |path| format!("# {}", relative(&root, path)), stub)
}

fn public(name: &str) -> bool {
	!name.starts_with('_')
		|| (name.starts_with("__") && name.ends_with("__"))
		|| (name.len() > 1 && name[1..].bytes().all(|b| b.is_ascii_digit()))
}

fn alias(node: &StmtAnnAssign) -> bool {
	node.value.is_some()
		&& match &*node.annotation {
			Expr::Name(name) => name.id == "TypeAlias",
			Expr::Attribute(attr) => attr.attr.as_str() == "TypeAlias",
			_ => false,
		}
}

// A public alias can expose a private variant class declared elsewhere in the module.
#[derive(Default)]
struct Aliases(HashSet<String>);
impl<'a> Visitor<'a> for Aliases {
	fn visit_stmt(&mut self, stmt: &'a Stmt) {
		if let Stmt::AnnAssign(node) = stmt
			&& alias(node)
		{
			match node.value.as_deref() {
				Some(Expr::Name(n)) => {
					self.0.insert(n.id.to_string());
				}
				Some(Expr::StringLiteral(s)) => {
					self.0.insert(s.value.to_str().to_owned());
				}
				_ => {}
			}
		}
		visitor::walk_stmt(self, stmt);
	}
}

#[derive(Default)]
struct Groups(HashSet<usize>);

impl<'a> Visitor<'a> for Groups {
	fn visit_expr(&mut self, expr: &'a Expr) {
		if let Expr::Subscript(sub) = expr
			&& let Expr::Tuple(tuple) = &*sub.slice
			&& tuple.parenthesized
			&& !tuple.elts.is_empty()
		{
			self.0.insert(tuple.range.start().to_usize());
			self.0.insert(tuple.range.end().to_usize() - 1);
		}
		visitor::walk_expr(self, expr);
	}
}

fn stub(source: &str) -> Result<String> {
	let mut suite = ruff_python_parser::parse_module(source)?.into_suite();
	let mut aliases = Aliases::default();
	aliases.visit_body(&suite);
	let mut out = String::new();
	aliases.write(&mut suite, "", &mut out)?;
	// AstUnparse groups tuple subscripts. Remove only their outer parentheses,
	// leaving nested tuple values, empty tuples and quoted annotations intact.
	let mut groups = Groups::default();
	groups.visit_body(ruff_python_parser::parse_module(&out)?.suite());
	let mut offset = 0;
	out.retain(|c| {
		let keep = !groups.0.contains(&offset);
		offset += c.len_utf8();
		keep
	});
	Ok(out)
}

impl Aliases {
	fn write(&self, body: &mut [Stmt], pad: &str, out: &mut String) -> Result<()> {
		let indent = Indentation::default();
		let generator = || Generator::new(&indent, Default::default()).with_mode(Mode::AstUnparse);
		for stmt in body {
			let mut function = false;
			let mut returns = None;
			let mut members = None;
			match stmt {
				Stmt::If(branch) => {
					let test = generator().expr(&branch.test);
					if test.ends_with("TYPE_CHECKING") {
						if !test.starts_with("not ") {
							self.write(&mut branch.body, pad, out)?;
						}
						for clause in &mut branch.elif_else_clauses {
							if clause.test.is_some() {
								bail!("unexpected elif under {test}");
							}
							self.write(&mut clause.body, pad, out)?;
						}
					} else if branch
						.body
						.iter()
						.chain(branch.elif_else_clauses.iter().flat_map(|c| &c.body))
						.any(|s| matches!(s, Stmt::ClassDef(_) | Stmt::FunctionDef(_)))
					{
						bail!("declaration under if {test}");
					}
					continue;
				}
				Stmt::ClassDef(class) if public(&class.name) || self.0.contains(class.name.as_str()) => {
					members = Some(std::mem::take(&mut class.body));
				}
				Stmt::FunctionDef(def) if public(&def.name) => {
					def.body.clear();
					returns = def.returns.take();
					function = true;
				}
				Stmt::AnnAssign(node) if matches!(&*node.target,Expr::Name(n) if public(&n.id)) => {
					if !alias(node) {
						node.value = None;
					}
				}
				Stmt::Assign(node)
					if node.targets.iter().all(|t| matches!(t,Expr::Name(n) if public(&n.id)))
						&& node
							.targets
							.iter()
							.any(|t| matches!(t,Expr::Name(n) if !n.id.starts_with("__") || n.id=="__all__")) => {}
				Stmt::TypeAlias(node) if matches!(&*node.name,Expr::Name(n) if public(&n.id)) => {}
				_ => continue,
			}
			let declaration = generator().stmt(stmt);
			for line in declaration.trim().lines() {
				out.push_str(pad);
				if function && let Some(signature) = line.strip_suffix(':') {
					out.push_str(signature);
					// Ruff gives returns the precedence of an attribute receiver.
					if let Some(expr) = &returns {
						out.push_str(" -> ");
						out.push_str(&generator().expr(expr));
					}
					out.push_str(": ...");
				} else {
					out.push_str(line);
				}
				out.push('\n');
			}
			if let Some(mut members) = members {
				let start = out.len();
				self.write(&mut members, &format!("{pad}    "), out)?;
				if start == out.len() {
					out.push_str(&format!("{pad}    ...\n"));
				}
			}
		}
		Ok(())
	}
}

#[cfg(test)]
mod test;
