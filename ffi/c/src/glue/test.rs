use super::*;

fn export(name: &str, lib: &str, keys: Option<&str>) -> Manifest {
	export_variant(name, lib, keys, false)
}

fn export_variant(name: &str, lib: &str, keys: Option<&str>, default: bool) -> Manifest {
	let cargo = Cargo {
		target_features: Default::default(),
		facade: Package {
			name: name.into(),
			lib: lib.into(),
			version: "0.1.0".into(),
			dir: std::env::current_dir().unwrap(),
			features: vec![],
		},
		crates: keys.into_iter().map(|keys| ("kio".into(), keys.into())).collect(),
		patch: String::new(),
		rust_version: None,
	};
	let mut api = crate::ir::Api::of(vec![]);
	let web = "wasm32-wasip1";
	api.targets = vec![web.into()];
	if default {
		api.targets.push(format!("{web}@default"));
	}
	manifest(&Abi::new(&api, lib), &cargo, Path::new("export"), web, default).unwrap()
}

#[test]
fn clock_dependency() {
	let stand_in = export("task-web", "task_web", Some(r#"package = "task-kio", path = "kio""#));
	assert_eq!(stand_in.kio, None);
	assert!(!stand_in.at("0.1.0").contains("kio_reached"));

	for keys in [
		r#"path = "local", package = "kio""#,
		r#"package = "kio", version = "=0.7.2""#,
	] {
		let real = export("app", "app", Some(keys));
		assert_eq!(real.kio.as_deref(), Some("kio_reached"));
		assert!(real.at("0.1.0").contains("kio_reached = "));
		let reduced = export_variant("app", "app", Some(keys), true);
		assert!(reduced.at("0.1.0").contains("kio_reached = "));
	}
}

#[test]
fn clock_facade() {
	assert_eq!(export("task-kio", "kio", None).kio, None);
	let real = export("kio", "timers", None);
	assert_eq!(real.kio.as_deref(), Some("timers_export"));
	assert!(real.at("0.1.0").contains("timers_export = "));
}
