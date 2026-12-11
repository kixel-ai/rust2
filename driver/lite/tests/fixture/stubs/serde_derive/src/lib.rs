//! Derives an empty impl of serde's trait for a type without generics.

use proc_macro::{TokenStream, TokenTree};

fn name(input: TokenStream) -> String {
	let mut tokens = input.into_iter();
	while let Some(token) = tokens.next() {
		if let TokenTree::Ident(ident) = token
			&& matches!(ident.to_string().as_str(), "struct" | "enum")
			&& let Some(TokenTree::Ident(name)) = tokens.next()
		{
			return name.to_string();
		}
	}
	panic!("no type to derive for")
}

#[proc_macro_derive(Serialize)]
pub fn serialize(input: TokenStream) -> TokenStream {
	format!("impl ::serde::Serialize for {} {{}}", name(input)).parse().unwrap()
}

#[proc_macro_derive(Deserialize)]
pub fn deserialize(input: TokenStream) -> TokenStream {
	format!("impl<'de> ::serde::Deserialize<'de> for {} {{}}", name(input)).parse().unwrap()
}
