//! `#[derive(Message)]` for [rust2-web-message](../README.md): a struct or enum packed as
//! the plain JavaScript value TypeScript would name it, its fields by their Rust names.
//!
//! - A struct with named fields is an object of them, a tuple struct an array, a newtype
//!   its field's value, and a unit struct `null`.
//! - An enum is tagged by its variant's name: a unit variant is the name as a string, and
//!   any other an object of one key, the name, holding the variant's fields as its struct's.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

/// Implement `rust2_web_message::Message` for a struct or enum each of whose fields does.
#[proc_macro_derive(Message)]
pub fn derive_message(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
	let mut input = parse_macro_input!(input as DeriveInput);
	// Whether it packs as `null`, so an `Option` of it would not return as it was: a unit
	// struct does, and a newtype as its field does.
	let mut nullable = None;
	let (into, from) = match &input.data {
		Data::Struct(data) => {
			nullable = match &data.fields {
				Fields::Unit => Some(quote! { true }),
				Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
					let ty = &unnamed.unnamed[0].ty;
					Some(quote! { <#ty as ::rust2_web_message::Message>::NULLABLE })
				}
				_ => None,
			};
			let (pattern, into) = pack(quote!(Self), &data.fields);
			let from = unpack(quote!(Self), &data.fields);
			(quote! { let #pattern = self; #into }, from)
		}
		Data::Enum(data) => {
			let mut into = Vec::new();
			let mut units = Vec::new();
			let mut tagged = Vec::new();
			for variant in &data.variants {
				let ident = &variant.ident;
				let name = ident.unraw().to_string();
				let path = quote!(Self::#ident);
				if let Fields::Unit = variant.fields {
					into.push(quote! { #path => ::rust2_web_message::Value::String(#name.into()) });
					units.push(quote! { #name => Ok(#path) });
					continue;
				}
				let (pattern, packed) = pack(path.clone(), &variant.fields);
				into.push(quote! { #pattern => ::rust2_web_message::__derive::tagged(#name, #packed) });
				let unpacked = unpack(path, &variant.fields);
				tagged.push(quote! {
					#name => (|| -> ::core::result::Result<Self, ::rust2_web_message::Error> { #unpacked })()
						.map_err(|e| ::rust2_web_message::Error::at(::rust2_web_message::At::Variant(#name), e))
				});
			}
			let into = quote! { match self { #(#into,)* } };
			let from = quote! {
				match ::rust2_web_message::__derive::variant(value)? {
					(tag, ::core::option::Option::None) => match tag.as_str() {
						#(#units,)*
						_ => Err(::rust2_web_message::Error::Variant(tag)),
					},
					(tag, ::core::option::Option::Some(value)) => match tag.as_str() {
						#(#tagged,)*
						_ => Err(::rust2_web_message::Error::Variant(tag)),
					},
				}
			};
			(into, from)
		}
		Data::Union(data) => {
			return syn::Error::new(
				data.union_token.span,
				"a union has no Message: which field it holds is unknown",
			)
			.to_compile_error()
			.into();
		}
	};

	// Each type parameter a field may hold is a message too.
	let params: Vec<Ident> = input.generics.type_params().map(|p| p.ident.clone()).collect();
	let clause = input.generics.make_where_clause();
	for param in params {
		clause
			.predicates
			.push(syn::parse_quote!(#param: ::rust2_web_message::Message));
	}
	let ident = &input.ident;
	let nullable = nullable.map(|value| quote! { const NULLABLE: bool = #value; });
	let (generics, args, clause) = input.generics.split_for_impl();
	quote! {
		impl #generics ::rust2_web_message::Message for #ident #args #clause {
			#nullable

			fn into_value(self) -> ::rust2_web_message::Value {
				#into
			}

			fn from_value(value: ::rust2_web_message::Value) -> ::core::result::Result<Self, ::rust2_web_message::Error> {
				#from
			}
		}
	}
	.into()
}

/// The pattern binding each of `fields` of `path`, and the value packing them.
fn pack(path: TokenStream, fields: &Fields) -> (TokenStream, TokenStream) {
	match fields {
		Fields::Named(named) => {
			let idents: Vec<&Ident> = named.named.iter().filter_map(|f| f.ident.as_ref()).collect();
			let names = idents.iter().map(|i| i.unraw().to_string());
			(
				quote! { #path { #(#idents),* } },
				quote! {
					::rust2_web_message::Value::Object(::std::vec![
						#((::std::string::String::from(#names), ::rust2_web_message::Message::into_value(#idents)),)*
					])
				},
			)
		}
		Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => (
			quote! { #path(field) },
			quote! { ::rust2_web_message::Message::into_value(field) },
		),
		Fields::Unnamed(unnamed) => {
			let idents: Vec<Ident> = (0..unnamed.unnamed.len()).map(|i| format_ident!("field{i}")).collect();
			(
				quote! { #path(#(#idents),*) },
				quote! {
					::rust2_web_message::Value::Array(::std::vec![
						#(::rust2_web_message::Message::into_value(#idents),)*
					])
				},
			)
		}
		Fields::Unit => (path, quote! { ::rust2_web_message::Value::Null }),
	}
}

/// The body making `path` of `fields` from `value`, returning its result.
fn unpack(path: TokenStream, fields: &Fields) -> TokenStream {
	match fields {
		Fields::Named(named) => {
			let idents: Vec<&Ident> = named.named.iter().filter_map(|f| f.ident.as_ref()).collect();
			let names = idents.iter().map(|i| i.unraw().to_string());
			quote! {
				let mut fields = ::rust2_web_message::__derive::object(value)?;
				Ok(#path { #(#idents: ::rust2_web_message::__derive::field(&mut fields, #names)?,)* })
			}
		}
		Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => quote! {
			Ok(#path(::rust2_web_message::Message::from_value(value)?))
		},
		Fields::Unnamed(unnamed) => {
			let len = unnamed.unnamed.len();
			let indices = 0..len;
			quote! {
				let mut items = ::rust2_web_message::__derive::array(value, #len)?;
				Ok(#path(#(::rust2_web_message::__derive::element(&mut items, #indices)?,)*))
			}
		}
		Fields::Unit => quote! {
			::rust2_web_message::__derive::null(value)?;
			Ok(#path)
		},
	}
}
