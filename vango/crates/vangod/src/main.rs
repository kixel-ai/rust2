use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use vango_cache::{Client, Config, Daemon, Endpoint, Error, Namespace, Result};
#[cfg(target_os = "linux")]
use vango_cache::{Role, SystemSocket};

const DEFAULT_BYTES: u64 = 32 * 1024 * 1024 * 1024;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	/// Single-user Unix socket or Windows named pipe.
	#[arg(long, global = true)]
	socket: Option<PathBuf>,
	/// Use fixed system sockets under /run/vango.
	#[cfg(target_os = "linux")]
	#[arg(long, global = true, conflicts_with = "socket")]
	system: bool,
	#[command(subcommand)]
	command: Command,
}

#[derive(Subcommand)]
enum Command {
	/// Keep serving local cache requests.
	Serve {
		/// Private cache directory.
		#[arg(long)]
		directory: Option<PathBuf>,
		/// Retained action and blob bytes.
		#[arg(long, default_value_t = DEFAULT_BYTES)]
		max_bytes: u64,
		/// Enable a Linux role socket for an explicit GID (for example nix-public=30001).
		#[cfg(target_os = "linux")]
		#[arg(long = "group", value_parser = parse_group)]
		groups: Vec<SystemSocket>,
	},
	/// Check whether the daemon is accepting requests.
	Status,
	/// Report local and remote hits and saved compile CPU time.
	Stats {
		/// Print machine-readable counters.
		#[arg(long)]
		json: bool,
	},
	/// Evict least-recently-used action results.
	Gc {
		/// Retain at most this many bytes, excluding live leases [default: the daemon's --max-bytes].
		#[arg(long)]
		retain_bytes: Option<u64>,
	},
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
	match run(Cli::parse()).await {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("vangod: {error}");
			ExitCode::FAILURE
		}
	}
}

async fn run(cli: Cli) -> Result<()> {
	let endpoint = match cli.socket {
		Some(path) => Endpoint::at(path)?,
		#[cfg(target_os = "linux")]
		None if cli.system => Endpoint::system(Role::Admin),
		None => Endpoint::local()?,
	};
	let client = Client::new(endpoint.clone(), Namespace::Local);
	match cli.command {
		Command::Serve {
			directory,
			max_bytes,
			#[cfg(target_os = "linux")]
			groups,
		} => {
			let directory = match directory {
				Some(directory) => directory,
				#[cfg(target_os = "linux")]
				None if cli.system => PathBuf::from("/var/cache/vango"),
				None => default_directory()?,
			};
			// Checked here, since clap checks a subcommand's `requires` before it copies a global flag down.
			#[cfg(target_os = "linux")]
			if !cli.system && !groups.is_empty() {
				return Err(Error::Invalid("--group requires --system"));
			}
			#[cfg(target_os = "linux")]
			if cli.system {
				let daemon = Daemon::bind(Config::system(directory, max_bytes, groups))?;
				println!("ready");
				return daemon.serve().await;
			}
			let daemon = Daemon::bind(Config::local(directory, max_bytes, endpoint))?;
			println!("ready");
			daemon.serve().await
		}
		Command::Status => {
			client.status().await?;
			println!("running");
			Ok(())
		}
		Command::Stats { json } => {
			let stats = client.stats().await?;
			if json {
				println!("{}", serde_json::to_string(&stats)?);
			} else {
				println!(
					"local hits {}, local misses {}, remote hits {}",
					stats.local_hits, stats.local_misses, stats.remote_hits
				);
				println!("compile CPU nanoseconds saved {}", stats.compile_cpu_ns_saved);
				println!(
					"{} actions, {} blobs, {} bytes",
					stats.actions, stats.blobs, stats.bytes
				);
				println!("damaged blobs {}", stats.damaged_blobs);
			}
			Ok(())
		}
		Command::Gc { retain_bytes } => {
			println!("{}", serde_json::to_string(&client.gc(retain_bytes).await?)?);
			Ok(())
		}
	}
}

fn default_directory() -> Result<PathBuf> {
	#[cfg(target_os = "windows")]
	let default = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
	#[cfg(target_os = "macos")]
	let default = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Caches"));
	#[cfg(target_os = "linux")]
	let default = std::env::var_os("XDG_CACHE_HOME")
		.map(PathBuf::from)
		.or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
	Ok(default
		.ok_or(Error::Invalid("choose a cache directory with --directory"))?
		.join("vango"))
}

#[cfg(target_os = "linux")]
fn parse_group(value: &str) -> std::result::Result<SystemSocket, String> {
	let (role, group) = value.split_once('=').ok_or("expected role=gid")?;
	let role = match role {
		"agent" => Role::Agent,
		"nix-public" => Role::NixPublic,
		"nix-private" => Role::NixPrivate,
		"ci-public" => Role::CiPublic,
		"ci-private" => Role::CiPrivate,
		"release-public" => Role::ReleasePublic,
		"release-private" => Role::ReleasePrivate,
		_ => return Err(format!("unknown system socket role {role}")),
	};
	let group = group
		.parse::<u32>()
		.map_err(|error| format!("invalid group: {error}"))?;
	Ok(SystemSocket { role, group })
}
