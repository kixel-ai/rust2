//! Macros another crate defines, for the fixtures that call them.

use proc_macro::TokenStream;

/// `#[double] use path::Name;` imports `path::MockName` as `Name` under `cfg(test)`, as
/// `mockall_double`'s `#[double]` does.
#[proc_macro_attribute]
pub fn double(_: TokenStream, item: TokenStream) -> TokenStream {
	let source = item.to_string().replace(' ', "");
	let path = (source.strip_prefix("use").and_then(|rest| rest.strip_suffix(';'))).expect("`use path::Name;`");
	let (module, name) = path.rsplit_once("::").expect("a path with a module");
	format!("#[cfg(not(test))] use {path}; #[cfg(test)] use {module}::Mock{name} as {name};")
		.parse()
		.expect("valid tokens")
}

/// `#[derive(Answer)]` gives a unit struct an inherent `answer`, the same in every build.
#[proc_macro_derive(Answer)]
pub fn answer(item: TokenStream) -> TokenStream {
	let source = item.to_string();
	let name = (source.split_whitespace())
		.skip_while(|word| *word != "struct")
		.nth(1)
		.expect("a struct")
		.trim_end_matches(';');
	format!("impl {name} {{ pub fn answer() -> u32 {{ 42 }} }}")
		.parse()
		.expect("valid tokens")
}
