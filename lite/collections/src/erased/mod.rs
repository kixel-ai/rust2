//! The type-erased collections, which debug builds take at the crate root: each map or set
//! type instantiates one shared core whatever its key, value, or hasher types.
//!
//! Always compiled, so tests and Miri check them under `--release` too.

pub mod btree_map;
pub mod btree_set;
pub mod hash_map;
pub mod hash_set;

pub use btree_map::BTreeMap;
pub use btree_set::BTreeSet;
pub use hash_map::HashMap;
pub use hash_set::HashSet;
