//! A crate that denies every panic, and accepts some at each level.
#![cfg_attr(rust_pure, deny(rust_pure::panic))]

include!("../../sites.rs");

#[cfg(feature = "fails")]
macro_rules! denied {
	($(($lint:ident, |$a:ident| $site:expr),)*) => {
		$(pub mod $lint {
			use super::Args;

			pub fn public($a: &mut Args) -> u64 {
				$site
			}

			#[expect(dead_code)]
			fn private($a: &mut Args) -> u64 {
				$site
			}

			#[cfg_attr(rust_pure, allow(rust_pure::$lint, reason = "nested"))]
			pub mod nested {
				use super::Args;

				#[cfg_attr(rust_pure, deny(rust_pure::$lint))]
				pub fn again($a: &mut Args) -> u64 {
					$site
				}
			}
		})*
	};
}

#[cfg(feature = "fails")]
sites!(denied);

#[cfg(not(feature = "fails"))]
macro_rules! accepted {
	($(($lint:ident, |$a:ident| $site:expr),)*) => {
		$(pub mod $lint {
			use super::Args;

			#[cfg_attr(rust_pure, expect(rust_pure::$lint, reason = "accepted module"))]
			pub mod module {
				use super::Args;

				pub fn site($a: &mut Args) -> u64 {
					$site
				}
			}

			#[cfg_attr(rust_pure, expect(rust_pure::$lint, reason = "accepted function"))]
			pub fn function($a: &mut Args) -> u64 {
				$site
			}

			pub fn statement($a: &mut Args) -> u64 {
				#[cfg_attr(rust_pure, expect(rust_pure::$lint, reason = "accepted statement"))]
				let value = $site;
				value
			}

			pub fn expression($a: &mut Args) -> u64 {
				match $a.option {
					#[cfg_attr(rust_pure, expect(rust_pure::$lint, reason = "accepted expression"))]
					None => $site,
					Some(value) => value,
				}
			}

			#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "accepted group"))]
			pub fn group($a: &mut Args) -> u64 {
				$site
			}
		})*
	};
}

#[cfg(not(feature = "fails"))]
sites!(accepted);

/// A re-export answers for another crate's methods.
#[cfg_attr(
	all(rust_pure, not(feature = "exports")),
	expect(rust_pure::panic, reason = "accepted export")
)]
pub use std::time::Instant;
