use std::{net::SocketAddr, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use vango_cache::{Client, Config, Daemon, Endpoint, Error, Hub, Namespace, Oidc, Remote, Result};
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
		/// Also serve the store over HTTP/2 to other daemons at this address, such as a tailnet IP.
		#[arg(long)]
		hub: Option<SocketAddr>,
		/// Hub bearer tokens: a JSON object mapping each token's BLAKE3 hex digest to its grants, as in
		/// {"<digest>": {"read": ["public"], "write": ["public"]}}.
		#[arg(long, requires = "hub")]
		hub_tokens: Option<PathBuf>,
		/// Accept GitHub Actions OIDC tokens (audience "vango") from this repository owner's numeric ID,
		/// as `gh api users/OWNER --jq .id` prints it. Repeatable.
		#[arg(long = "hub-oidc-owner", requires = "hub")]
		hub_oidc_owners: Vec<u64>,
		/// Permit trusted runs of OWNER/REPO/.github/workflows/FILE to write. Repeatable.
		#[arg(long = "hub-oidc-workflow", requires = "hub_oidc_owners")]
		hub_oidc_workflows: Vec<String>,
		/// Fetch misses from, and upload commits to, a remote cache: a hub's http:// or https:// URL, or
		/// s3://bucket/prefix configured by the standard AWS environment variables.
		#[arg(long)]
		remote: Option<String>,
		/// A file holding the hub's bearer token, re-read for each request so it can rotate.
		#[arg(long, requires = "remote")]
		remote_token: Option<PathBuf>,
	},
	/// Check whether the daemon is accepting requests.
	Status {
		/// Print the remote cache's state as JSON.
		#[arg(long)]
		json: bool,
	},
	/// Wait until every accepted commit has settled and every commit queued for the remote cache has
	/// uploaded, as before an ephemeral runner ends. Prints upload counts as JSON, and fails if any upload
	/// failed.
	Flush,
	/// Print cumulative host counters as JSON without scanning inventory.
	Counters,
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
			hub,
			hub_tokens,
			hub_oidc_owners,
			hub_oidc_workflows,
			remote,
			remote_token,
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
			let mut config = if cli.system {
				Config::system(directory, max_bytes, groups)
			} else {
				Config::local(directory, max_bytes, endpoint)
			};
			#[cfg(not(target_os = "linux"))]
			let mut config = Config::local(directory, max_bytes, endpoint);
			if let Some(listen) = hub {
				let tokens = match hub_tokens {
					Some(path) => Hub::tokens(&std::fs::read_to_string(path)?)?,
					None => Default::default(),
				};
				let oidc = (!hub_oidc_owners.is_empty()).then(|| Oidc {
					issuer: Oidc::GITHUB.into(),
					owners: hub_oidc_owners,
					workflows: hub_oidc_workflows,
				});
				config.hub = Some(Hub { listen, tokens, oidc });
			}
			config.remote = match (remote, remote_token) {
				(None, _) => None,
				(Some(url), None) if url.starts_with("s3://") => Some(Remote::s3(&url)?),
				(Some(url), Some(token)) if !url.starts_with("s3://") => Some(Remote::hub(&url, token)?),
				(Some(_), _) => {
					return Err(Error::Invalid(
						"a hub remote needs --remote-token, and an S3 remote takes AWS credentials instead",
					));
				}
			};
			let daemon = Daemon::bind(config)?;
			if let Some(addr) = daemon.hub_addr() {
				println!("hub {addr}");
			}
			println!("ready");
			daemon.serve().await
		}
		Command::Status { json } => {
			let status = client.status().await?;
			if json {
				println!("{}", serde_json::to_string(&status)?);
				return Ok(());
			}
			println!("running");
			if let Some(remote) = status.remote {
				println!(
					"remote {:?} {:?}, {} queued, {:?}",
					remote.backend, remote.health, remote.queued, remote.uploads
				);
			}
			Ok(())
		}
		Command::Flush => {
			let uploads = client.flush().await?;
			println!("{}", serde_json::to_string(&uploads)?);
			if uploads.failed > 0 {
				return Err(Error::Refused(format!("{} uploads failed", uploads.failed)));
			}
			Ok(())
		}
		Command::Counters => {
			println!("{}", serde_json::to_string(&client.counters().await?)?);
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
