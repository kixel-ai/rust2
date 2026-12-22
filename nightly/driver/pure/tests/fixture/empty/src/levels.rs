//! Each lint denied on a module, function, statement and expression, beside code left alone.
include!("../../sites.rs");

macro_rules! denied {
	($(($lint:ident, |$a:ident| $site:expr),)*) => {
		$(pub mod $lint {
			use super::Args;

			#[cfg_attr(rust_pure, deny(rust_pure::$lint))]
			pub mod module {
				use super::Args;

				pub fn site($a: &mut Args) -> u64 {
					$site
				}
			}

			#[cfg_attr(rust_pure, deny(rust_pure::$lint))]
			pub fn function($a: &mut Args) -> u64 {
				$site
			}

			pub fn statement($a: &mut Args) -> u64 {
				let before = $site;
				#[cfg_attr(rust_pure, deny(rust_pure::$lint))]
				let denied = $site;
				before ^ denied
			}

			pub fn expression($a: &mut Args) -> u64 {
				let before = $site;
				match before {
					#[cfg_attr(rust_pure, deny(rust_pure::$lint))]
					0 => $site,
					_ => before,
				}
			}

			pub fn unmarked($a: &mut Args) -> u64 {
				$site
			}
		})*
	};
}

sites!(denied);
