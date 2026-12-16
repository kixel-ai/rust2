//! Cargo's incremental session and mount layout.
use super::*;

pub(super) struct Incremental {
	pub mounts: vango_cache::Mounts,
	pub seed: vango_cache::Seed,
}

impl Incremental {
	pub fn prepare(state: &State, cwd: &Path, out: &Path, unit: &Unit, key: &mut Hasher) -> Option<Self> {
		let parent = unit.incremental.as_ref()?;
		// Replaying an expanded @ argument would expand it a second time. Rustc's own
		// rpath calculation also needs the original layout between outputs and dylibs.
		if !cfg!(target_os = "linux") || unit.args.iter().any(|(_, arg)| arg.starts_with('@')) || unit.rpath {
			return None;
		}
		let mut mounted = key.clone();
		mounted.update(b"vango-mounts/2");
		let dir = cwd.join(parent).join(format!("vango-{}", mounted.finalize().to_hex()));
		fs::create_dir_all(&dir).ok()?;
		let mounts = vango_cache::Mounts::incremental(cwd, out, &dir, target_dir(out, unit.target.as_deref())).ok()?;
		state.probe_mounts(&mounts).ok()?;
		mounted.update(mounts.cwd().as_os_str().as_encoded_bytes());
		*key = mounted;
		Some(Self {
			mounts,
			seed: vango_cache::Seed::new(dir),
		})
	}
}
