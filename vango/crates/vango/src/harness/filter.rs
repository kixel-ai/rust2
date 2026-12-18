use super::*;
use guppy::{
	PackageId,
	graph::{PackageGraph, cargo::BuildPlatform},
};
use nextest_filtering::{
	BinaryQuery, CompiledExpr, EvalContext, Filterset, FiltersetKind, KnownGroups, ParseContext, TestQuery,
};
use nextest_metadata::{RustBinaryId, RustTestBinaryKind, TestCaseName};

#[derive(Clone, Copy)]
pub(super) enum Partition {
	Count(u64, u64),
	Hash(u64, u64),
}

impl std::str::FromStr for Partition {
	type Err = anyhow::Error;
	fn from_str(s: &str) -> Result<Self> {
		let syntax = "expected count:M/N or hash:M/N with 1 <= M <= N";
		let (kind, range) = s.split_once(':').context(syntax)?;
		let (m, n) = range.split_once('/').context(syntax)?;
		let (m, n) = (m.parse::<u64>()?, n.parse::<u64>()?);
		anyhow::ensure!((1..=n).contains(&m), syntax);
		match kind {
			"count" => Ok(Self::Count(m - 1, n)),
			"hash" => Ok(Self::Hash(m - 1, n)),
			_ => anyhow::bail!(syntax),
		}
	}
}

pub(super) fn compile(session: &Session, inputs: &[String]) -> Result<Vec<Filterset>> {
	if inputs.is_empty() {
		return Ok(vec![]);
	}
	// Supply guppy's required Cargo metadata fields from the resolved graph.
	// Running cargo metadata here would resolve a second, possibly different graph.
	let mut data = session.workspace.metadata();
	data["version"] = 1.into();
	data["target_directory"] = serde_json::to_value(session.workspace.root.join("target"))?;
	for node in data["resolve"]["nodes"].as_array_mut().unwrap() {
		node["dependencies"] = node["deps"]
			.as_array()
			.unwrap()
			.iter()
			.map(|dep| dep["pkg"].clone())
			.collect();
	}
	let graph = PackageGraph::from_json(data.to_string())?;
	let context = ParseContext::new(&graph);
	inputs
		.iter()
		.map(|input| {
			Filterset::parse(
				input.clone(),
				&context,
				FiltersetKind::OverrideFilter,
				&KnownGroups::Unavailable,
			)
			.map_err(|e| anyhow::anyhow!("invalid filterset {input:?}: {e:?}"))
		})
		.collect()
}

pub(super) struct Selection<'a> {
	pub filters: &'a [Filterset],
	pub partition: Option<Partition>,
	pub unit: &'a Unit,
	pub package: &'a str,
}

impl Selection<'_> {
	pub fn active(&self) -> bool {
		!self.filters.is_empty() || self.partition.is_some()
	}
	pub fn matches(&self, name: Option<&str>) -> bool {
		if self.filters.is_empty() {
			return true;
		}
		let target = &self.unit.target;
		let kind = if target.is_proc_macro() {
			RustTestBinaryKind::PROC_MACRO
		} else if self.unit.is_lib() {
			RustTestBinaryKind::LIB
		} else {
			RustTestBinaryKind::new(target.kind[0].to_string())
		};
		let binary_query = BinaryQuery {
			package_id: &PackageId::new(self.unit.package.repr.clone()),
			binary_id: &RustBinaryId::from_parts(self.package, &kind, &target.name),
			binary_name: &target.name,
			kind: &kind,
			platform: if target.is_proc_macro() {
				BuildPlatform::Host
			} else {
				BuildPlatform::Target
			},
		};
		let cx = EvalContext {
			default_filter: &CompiledExpr::ALL,
		};
		match name {
			None => self
				.filters
				.iter()
				.any(|f| f.matches_binary(&binary_query, &cx) != Some(false)),
			Some(name) => {
				let query = TestQuery {
					binary_query,
					test_name: &TestCaseName::new(name),
				};
				self.filters.iter().any(|f| f.matches_test(&query, &cx))
			}
		}
	}
	pub fn apply(&self, names: &mut Vec<String>, ignored: &std::collections::HashSet<String>) {
		names.retain(|name| self.matches(Some(name)));
		let mut counts = [0u64; 2];
		match self.partition {
			Some(Partition::Count(m, n)) => names.retain(|name| {
				let index = &mut counts[usize::from(ignored.contains(name))];
				let keep = *index % n == m;
				*index += 1;
				keep
			}),
			Some(Partition::Hash(m, n)) => names.retain(|name| xxhash_rust::xxh64::xxh64(name.as_bytes(), 0) % n == m),
			None => {}
		}
	}
}
