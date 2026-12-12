//! Turn each declaration an old consumer saw into type checks against the replacement module.

use anyhow::{Result, anyhow, bail};
use oxc::allocator::Allocator;
use oxc::ast::ast::{
	BindingPattern, Class, ClassElement, Declaration, FormalParameters, MethodDefinitionKind, PropertyKey, Statement,
	TSMethodSignatureKind, TSSignature, TSType, TSTypeAnnotation, TSTypeOperatorOperator, TSTypeParameter,
	TSTypeParameterDeclaration,
};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType, Span};

/// The module of type checks that each use of `previous`'s declarations, a `.d.ts`, still
/// type-checks against the module it is appended to, which is the replacement's declarations.
///
/// The expectations live inside the candidate module so a brand or a private class referenced in
/// an old signature has the identity it will have when that consumer recompiles. A declaration
/// form it cannot probe fails rather than going unchecked.
pub fn probes(previous: &str) -> Result<String> {
	let allocator = Allocator::default();
	let parsed = Parser::new(&allocator, previous, SourceType::d_ts()).parse();
	if !parsed.diagnostics.is_empty() {
		let errors: Vec<_> = parsed.diagnostics.into_iter().map(|error| error.to_string()).collect();
		bail!("the previous declarations do not parse: {}", errors.join("; "));
	}
	let mut probes = Probes {
		source: previous,
		checks: vec![
			r#"import * as $api from "./candidate.ts";"#.into(),
			"namespace $compat {".into(),
			"type Check<T, U extends T> = U;".into(),
			"type Writable<T> = { -readonly [K in keyof T]: T[K] };".into(),
			"type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;".into(),
			"type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];".into(),
		],
		index: 0,
	};
	for statement in &parsed.program.body {
		probes.statement(statement)?;
	}
	Ok(probes.checks.join("\n") + "\n}\n")
}

struct Probes<'s> {
	source: &'s str,
	checks: Vec<String>,
	index: usize,
}

/// A callable's type parameters, parameters, and return type, from a function, a class's method,
/// or an interface's.
struct Callable<'s, 'a> {
	type_parameters: Option<&'s TSTypeParameterDeclaration<'a>>,
	params: &'s FormalParameters<'a>,
	return_type: Option<&'s TSTypeAnnotation<'a>>,
}

fn generic(params: &[String]) -> String {
	if params.is_empty() {
		String::new()
	} else {
		format!("<{}>", params.join(", "))
	}
}

fn type_params<'s, 'a>(declaration: Option<&'s TSTypeParameterDeclaration<'a>>) -> &'s [TSTypeParameter<'a>] {
	declaration.map_or(&[], |declaration| declaration.params.as_slice())
}

fn names(params: &[TSTypeParameter<'_>]) -> Vec<String> {
	params.iter().map(|param| param.name.name.to_string()).collect()
}

impl Probes<'_> {
	fn text(&self, span: Span) -> &str {
		&self.source[span.start as usize..span.end as usize]
	}

	fn texts(&self, params: &[TSTypeParameter<'_>]) -> Vec<String> {
		params.iter().map(|param| self.text(param.span).to_string()).collect()
	}

	fn next(&mut self) -> usize {
		self.index += 1;
		self.index - 1
	}

	fn check(&mut self, expected: &str, actual: &str, params: &str) {
		let index = self.next();
		self.checks
			.push(format!("type $check{index}{params} = Check<{expected}, {actual}>;"));
	}

	fn members(&mut self, old: &str, next: &str, params: &str) {
		// Structural assignment permits missing optional properties and ignores readonly.
		self.check(&format!("keyof {next}"), &format!("keyof {old}"), params);
		self.check(&format!("WriteKeys<{next}>"), &format!("WriteKeys<{old}>"), params);
	}

	/// TS permits dropping parameters in an assignment and treats method parameters bivariantly,
	/// so type-check the calls themselves at every arity the old API allowed.
	fn call(&mut self, item: &Callable<'_, '_>, target: &str, outer: &[TSTypeParameter<'_>]) -> Result<()> {
		let inner = type_params(item.type_parameters);
		let mut all = self.texts(outer);
		all.extend(self.texts(inner));
		let params = generic(&all);
		let types = generic(&names(inner));
		let mut inputs = Vec::new();
		let mut args = Vec::new();
		let mut calls = Vec::new();
		let result = item.return_type.map(|annotation| &annotation.type_annotation);
		let mut call = |args: &[String]| {
			let expr = format!("{target}{types}({})", args.join(", "));
			calls.push(match result {
				Some(result) if !matches!(result, TSType::TSVoidKeyword(_)) => {
					format!("{{ const $result: {} = {expr}; }}", self.text(result.span()))
				}
				_ => format!("{expr};"),
			});
		};
		for param in &item.params.items {
			let BindingPattern::BindingIdentifier(id) = &param.pattern else {
				bail!("unsupported previous parameter: {}", self.text(param.span));
			};
			if param.optional {
				call(&args);
			}
			args.push(id.name.to_string());
			inputs.push(self.text(param.span).to_string());
		}
		if let Some(rest) = &item.params.rest {
			let BindingPattern::BindingIdentifier(id) = &rest.rest.argument else {
				bail!("unsupported previous parameter: {}", self.text(rest.span));
			};
			call(&args);
			args.push(format!("...{}", id.name));
			inputs.push(self.text(rest.span).to_string());
		}
		call(&args);
		let index = self.next();
		self.checks.push(format!(
			"function $call{index}{params}({}) {{ {} }}",
			inputs.join(", "),
			calls.join(" ")
		));
		Ok(())
	}

	fn statement(&mut self, statement: &Statement<'_>) -> Result<()> {
		let unsupported = || format!("unsupported previous declaration: {}", self.text(statement.span()));
		let (exported, item) = match statement {
			// `export {};`, which only marks the file a module.
			Statement::ExportNamedDeclaration(export) if export.specifiers.is_empty() => return Ok(()),
			Statement::ExportDeclaration(export) => (true, &export.declaration),
			_ => match statement.as_declaration() {
				Some(item) => (false, item),
				None => bail!(unsupported()),
			},
		};
		let (id, variable) = match item {
			Declaration::VariableDeclaration(variable) if variable.declarations.len() == 1 => {
				let declarator = &variable.declarations[0];
				let BindingPattern::BindingIdentifier(id) = &declarator.id else {
					bail!(unsupported())
				};
				(id.as_ref(), Some(declarator))
			}
			Declaration::FunctionDeclaration(function) => {
				(function.id.as_ref().ok_or_else(|| anyhow!(unsupported()))?, None)
			}
			Declaration::ClassDeclaration(class) => (class.id.as_ref().ok_or_else(|| anyhow!(unsupported()))?, None),
			Declaration::TSTypeAliasDeclaration(alias) => (&alias.id, None),
			Declaration::TSInterfaceDeclaration(interface) => (&interface.id, None),
			// Named declarations a caller reaches only through the exported ones, as written.
			Declaration::TSEnumDeclaration(_)
			| Declaration::TSNamespaceDeclaration(_)
			| Declaration::TSGlobalDeclaration(_)
			| Declaration::TSImportEqualsDeclaration(_)
				if !exported =>
			{
				self.checks.push(self.text(item.span()).to_string());
				return Ok(());
			}
			_ => bail!(unsupported()),
		};
		let unique = variable.is_some_and(|declarator| {
			matches!(
				declarator.type_annotation.as_deref().map(|annotation| &annotation.type_annotation),
				Some(TSType::TSTypeOperatorType(operator)) if operator.operator == TSTypeOperatorOperator::Unique
			)
		});
		if !exported {
			if !unique {
				self.checks.push(self.text(item.span()).to_string());
			}
			return Ok(());
		}
		let name = id.name.as_str();
		let old = format!("$old{}_{name}", self.next());
		let next = format!("$api.{name}");
		let item_params = match item {
			Declaration::FunctionDeclaration(function) => type_params(function.type_parameters.as_deref()),
			Declaration::ClassDeclaration(class) => type_params(class.type_parameters.as_deref()),
			Declaration::TSTypeAliasDeclaration(alias) => type_params(alias.type_parameters.as_deref()),
			Declaration::TSInterfaceDeclaration(interface) => type_params(interface.type_parameters.as_deref()),
			_ => &[],
		};
		let params = generic(&self.texts(item_params));
		let args = generic(&names(item_params));
		if unique {
			self.check(
				"true",
				&format!("typeof {next} extends symbol ? symbol extends typeof {next} ? false : true : false"),
				"",
			);
			return Ok(());
		}
		// Rename only the declaration, so all references to exported types use their current identity.
		let span = statement.span();
		self.checks.push(format!(
			"{}{old}{}",
			self.text(Span::new(span.start, id.span.start)),
			self.text(Span::new(id.span.end, span.end))
		));
		match item {
			Declaration::FunctionDeclaration(function) => {
				self.check(&format!("typeof {old}"), &format!("typeof {next}"), "");
				let callable = Callable {
					type_parameters: function.type_parameters.as_deref(),
					params: &function.params,
					return_type: function.return_type.as_deref(),
				};
				self.call(&callable, &next, &[])?;
			}
			Declaration::VariableDeclaration(_) => self.check(&format!("typeof {old}"), &format!("typeof {next}"), ""),
			Declaration::ClassDeclaration(class) => self.class(class, &old, &next, &params, &args)?,
			Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => {
				// Consumers can both construct these types and read them back from the runtime.
				let required = item_params.iter().filter(|param| param.default.is_none()).count();
				for supplied in required..=item_params.len() {
					let supplied = &item_params[..supplied];
					let scope = generic(&self.texts(supplied));
					let actual = generic(&names(supplied));
					self.check(&format!("{old}{actual}"), &format!("{next}{actual}"), &scope);
					self.check(&format!("{next}{actual}"), &format!("{old}{actual}"), &scope);
					self.members(&format!("{old}{actual}"), &format!("{next}{actual}"), &scope);
				}
				if let Declaration::TSInterfaceDeclaration(interface) = item {
					for member in &interface.body.body {
						let TSSignature::TSMethodSignature(method) = member else {
							continue;
						};
						if method.kind != TSMethodSignatureKind::Method || method.optional {
							continue;
						}
						let key = self.key(&method.key, method.computed);
						let callable = Callable {
							type_parameters: method.type_parameters.as_deref(),
							params: &method.params,
							return_type: method.return_type.as_deref(),
						};
						self.call(&callable, &format!("(null! as {next}{args})[{key}]"), item_params)?;
					}
				}
			}
			_ => unreachable!("matched above"),
		}
		Ok(())
	}

	fn class(&mut self, class: &Class<'_>, old: &str, next: &str, params: &str, args: &str) -> Result<()> {
		let outer = type_params(class.type_parameters.as_deref());
		self.check(
			&format!("Pick<{old}{args}, keyof {old}{args}>"),
			&format!("{next}{args}"),
			params,
		);
		self.members(&format!("{old}{args}"), &format!("{next}{args}"), params);
		self.check(
			&format!("Omit<typeof {old}, \"prototype\">"),
			&format!("typeof {next}"),
			"",
		);
		let constructs = class.body.body.iter().any(|member| {
			matches!(member, ClassElement::MethodDefinition(method) if method.kind == MethodDefinitionKind::Constructor)
		});
		if !constructs {
			let index = self.next();
			self.checks.push(format!(
				"function $new{index}{params}(...args: ConstructorParameters<typeof {old}{args}>) {{ return new {next}{args}(...args); }}"
			));
		}
		for member in &class.body.body {
			let ClassElement::MethodDefinition(method) = member else {
				continue;
			};
			if method
				.accessibility
				.is_some_and(|access| !matches!(access, oxc::ast::ast::TSAccessibility::Public))
				|| matches!(method.key, PropertyKey::PrivateIdentifier(_))
			{
				continue;
			}
			let callable = Callable {
				type_parameters: method.value.type_parameters.as_deref(),
				params: &method.value.params,
				return_type: method.value.return_type.as_deref(),
			};
			match method.kind {
				MethodDefinitionKind::Constructor => self.call(&callable, &format!("new {next}{args}"), outer)?,
				MethodDefinitionKind::Method if !method.optional => {
					let receiver = if method.r#static {
						next.to_string()
					} else {
						format!("(null! as {next}{args})")
					};
					let key = self.key(&method.key, method.computed);
					self.call(&callable, &format!("{receiver}[{key}]"), outer)?;
				}
				_ => {}
			}
		}
		Ok(())
	}

	/// A member's key as an index expression: an identifier's name as a string literal, any other
	/// key as written.
	fn key(&self, key: &PropertyKey<'_>, computed: bool) -> String {
		match key {
			PropertyKey::StaticIdentifier(id) if !computed => {
				serde_json::to_string(id.name.as_str()).expect("a string serializes")
			}
			_ => self.text(key.span()).to_string(),
		}
	}
}
