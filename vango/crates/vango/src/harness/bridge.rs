//! Select event adapters under the layout lock. If neither libtest ABI compiles, use stock one-case processes.
use super::*;
use crate::{layout::Layouts, profile::Panic, unit::CompileKind};
use vango_cache::Hasher;

const SOURCE: &str = include_str!("adapter.rs");

pub(crate) fn install(session: &Session, layouts: &mut Layouts, toolchain: &[u8]) -> Result<()> {
	let bootstrap = session.config.effective_env("RUSTC_BOOTSTRAP");
	if session.mir.is_some() || bootstrap.is_some_and(|value| value == "-1") {
		return Ok(());
	}
	let strategies = session
		.graph
		.units
		.iter()
		.filter(|unit| unit.mode == Mode::Test && unit.target.harness)
		.map(|unit| (unit.kind, unit.profile.panic))
		.collect::<std::collections::BTreeSet<_>>();
	for (kind, panic) in strategies {
		let layout = match kind {
			CompileKind::Host => &mut layouts.host,
			CompileKind::Target => layouts.target.as_mut().unwrap_or(&mut layouts.host),
		};
		let platform = session.toolchain.platform(kind);

		let mut hash = Hasher::new();
		hash.update(SOURCE.as_bytes());
		hash.update(toolchain);
		hash.update(platform.triple.as_bytes());
		hash.update(&[panic as u8]);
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
					// Inlined std functions can embed the producer’s sysroot with rust-src installed.
					.arg("--remap-path-prefix")
					.arg(format!("{}=.", rustc::utf8(&session.workspace.root)?))
					.arg("--remap-path-prefix")
					.arg(format!("{}=/rust", rustc::utf8(&session.toolchain.sysroot)?))
					.args((panic == Panic::Abort).then_some("-Cpanic=abort"))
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
			layout.adapters.insert(panic, output);
		} else {
			eprintln!("vango: using isolated stock libtest processes for {}", platform.triple);
		}
	}
	Ok(())
}
