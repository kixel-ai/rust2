//! Select an event adapter once per target under the layout lock. If neither
//! libtest ABI compiles, use stock one-case processes for this toolchain.
use super::*;
use crate::{layout::Layouts, unit::CompileKind};
use vango_cache::Hasher;

const SOURCE: &str = include_str!("adapter.rs");

pub(crate) fn install(session: &Session, layouts: &mut Layouts, toolchain: &[u8]) -> Result<()> {
	if session.mir.is_some() || env::var("RUSTC_BOOTSTRAP").as_deref() == Ok("-1") {
		return Ok(());
	}
	for kind in [CompileKind::Host, CompileKind::Target] {
		if !session
			.graph
			.units
			.iter()
			.any(|u| u.kind == kind && u.mode == Mode::Test && u.target.harness)
		{
			continue;
		}
		let layout = match kind {
			CompileKind::Host => &mut layouts.host,
			CompileKind::Target => layouts.target.as_mut().unwrap_or(&mut layouts.host),
		};
		let platform = session.toolchain.platform(kind);
		let mut hash = Hasher::new();
		hash.update(SOURCE.as_bytes());
		hash.update(toolchain);
		hash.update(platform.triple.as_bytes());
		hash.update(&serde_json::to_vec(&platform.rustflags)?);
		let output = layout.build.join(format!("libvango_adapter-{}.rlib", hash.finalize()));
		if !output.try_exists()? {
			let dir = tempfile::tempdir_in(&layout.build)?;
			let file = dir.path().join("libvango_adapter.rlib");
			for api in ["owned", "borrowed"] {
				let mut child = Command::new(&session.toolchain.rustc)
					.current_dir(&session.workspace.root)
					.env("RUSTC_BOOTSTRAP", "vango_adapter")
					.args([
						"--crate-name",
						"vango_adapter",
						"--edition=2024",
						"--crate-type=rlib",
						"--target",
						&platform.triple,
						"--cfg",
						api,
					])
					// The adapter is an observed input of every harness. Even inlined std
					// functions can embed the producer's sysroot when rust-src is installed.
					.arg("--remap-path-prefix")
					.arg(format!("{}=.", rustc::utf8(&session.workspace.root)?))
					.arg("--remap-path-prefix")
					.arg(format!("{}=/rust", rustc::utf8(&session.toolchain.sysroot)?))
					.args(&platform.rustflags)
					.arg("-o")
					.arg(&file)
					.arg("-")
					.stdin(std::process::Stdio::piped())
					.stderr(std::process::Stdio::piped())
					.spawn()?;
				let sent = child.stdin.take().unwrap().write_all(SOURCE.as_bytes());
				let probe = child.wait_with_output()?;
				if probe.status.success() {
					sent?;
					std::fs::rename(&file, &output)?;
					break;
				}
				anyhow::ensure!(
					probe.status.code() == Some(1),
					"probing libtest: {}",
					String::from_utf8_lossy(&probe.stderr)
				);
			}
		}
		if output.try_exists()? {
			layout.adapter = Some(output);
		} else {
			eprintln!("vango: using isolated stock libtest processes for {}", platform.triple);
		}
	}
	Ok(())
}
