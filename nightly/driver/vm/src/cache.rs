//! Persist executable programs, never verdicts. The invocation locates an entry,
//! whose rustc dep-info completes the key before any bytecode is decoded.
use rustc_span::source_map::{FileLoader, RealFileLoader};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use rustc_middle::ty::TyCtxt;
use serde::{Deserialize, Serialize};

use crate::{Mode, Result, vm::Program};

// Hash the exact bytes returned to rustc. Reopening the file after analysis
// could pair a previous program with an edit made while compiling. The source
// map alone also loses non-UTF-8 include_bytes! contents.
#[derive(Clone, Default)]
pub struct Sources(Arc<Mutex<Reads>>);

#[derive(Default)]
struct Reads {
	files: BTreeMap<PathBuf, [u8; 32]>,
	// Module resolution probes both foo.rs and foo/mod.rs, but reads only one.
	probes: BTreeSet<(PathBuf, bool)>,
}

impl Sources {
	fn record(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
		let digest = *blake3::hash(bytes).as_bytes();
		let mut seen = self.0.lock().unwrap();
		if *seen.files.entry(path.to_owned()).or_insert(digest) != digest {
			return Err(io::Error::other(format!(
				"changed during compilation: {}",
				path.display()
			)));
		}
		Ok(())
	}
}
impl FileLoader for Sources {
	fn file_exists(&self, path: &Path) -> bool {
		let exists = RealFileLoader.file_exists(path);
		self.0.lock().unwrap().probes.insert((path.to_owned(), exists));
		exists
	}
	fn current_directory(&self) -> io::Result<PathBuf> {
		RealFileLoader.current_directory()
	}
	fn read_file(&self, path: &Path) -> io::Result<String> {
		let text = RealFileLoader.read_file(path)?;
		self.record(path, text.as_bytes())?;
		Ok(text)
	}
	fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
		let bytes = RealFileLoader.read_binary_file(path)?;
		self.record(path, &bytes)?;
		Ok(bytes)
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Proof {
	Yolo,
	Checked,
}

pub struct Cache {
	required: Proof,
	pub sources: Sources,
	started: SystemTime,
	diagnostics: Option<PathBuf>,
	path: PathBuf,
	invocation: [u8; 32],
}

#[derive(Serialize, Deserialize)]
struct Inputs {
	deps: BTreeSet<PathBuf>,
	probes: BTreeSet<(PathBuf, bool)>,
	files: BTreeSet<PathBuf>,
	vars: BTreeSet<String>,
	build: Option<PathBuf>,
}

impl Inputs {
	fn collect(tcx: TyCtxt<'_>, sources: &Sources) -> Self {
		// Include explicit dep-info from macros and every transitive crate.
		let sess = tcx.sess;
		let reads = sources.0.lock().unwrap();
		let mut files: BTreeSet<_> = reads.files.keys().cloned().collect();
		files.extend(sess.file_depinfo.borrow().iter().map(|s| PathBuf::from(s.as_str())));
		let mut deps = BTreeSet::new();
		for &num in tcx.crates(()) {
			let source = tcx.used_crate_source(num);
			deps.extend(
				[&source.dylib, &source.rlib, &source.rmeta]
					.into_iter()
					.filter_map(|p| p.clone()),
			);
		}
		let vars = sess
			.env_depinfo
			.borrow()
			.iter()
			.map(|(key, _)| key.to_string())
			.collect();
		Self {
			deps,
			probes: reads.probes.clone(),
			files,
			vars,
			build: env::var_os("OUT_DIR").map(PathBuf::from),
		}
	}

	fn sources(&self, invocation: &[u8; 32], compiler: Option<&Sources>) -> Result<[u8; 32]> {
		let mut hash = blake3::Hasher::new();
		hash.update(invocation);
		hash.update(&postcard::to_allocvec(self)?);
		let seen = compiler.map(|s| s.0.lock().unwrap());
		for path in &self.files {
			if let Some(digest) = seen.as_ref().and_then(|s| s.files.get(path)) {
				hash.update(digest);
			} else {
				let mut file = blake3::Hasher::new();
				file.update_reader(fs::File::open(path)?)?;
				hash.update(file.finalize().as_bytes());
			}
		}
		for key in &self.vars {
			let value = env::var_os(key);
			hash.update(&postcard::to_allocvec(&value.as_ref().map(|v| v.as_encoded_bytes()))?);
		}
		// Cargo stores build-script directives alongside OUT_DIR. Generated
		// files actually read by the compiler also appear in file_depinfo.
		if let Some(dir) = &self.build
			&& let Some(parent) = dir.parent()
		{
			let path = parent.join("output");
			match fs::read(path) {
				Ok(output) => {
					hash.update(blake3::hash(&output).as_bytes());
				}
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
				Err(e) => return Err(e.into()),
			}
		}
		Ok(*hash.finalize().as_bytes())
	}

	fn key(&self, sources: &[u8; 32], bytes: &[u8]) -> Result<[u8; 32]> {
		let mut hash = blake3::Hasher::new();
		hash.update(sources);
		for path in &self.deps {
			let mut file = blake3::Hasher::new();
			file.update_reader(fs::File::open(path)?)?;
			hash.update(file.finalize().as_bytes());
		}
		Ok(*hash.update(bytes).finalize().as_bytes())
	}
}

#[derive(Serialize, Deserialize)]
struct Header {
	proof: Proof,
	diagnostics: Vec<u8>,
	inputs: Inputs,
	sources: [u8; 32],
	key: [u8; 32],
}

impl Header {
	fn valid(&self, invocation: &[u8; 32], bytes: &[u8]) -> Result<bool> {
		match self.matches(invocation, bytes) {
			Err(e)
				if e.downcast_ref::<io::Error>()
					.is_some_and(|e| e.kind() == io::ErrorKind::NotFound) =>
			{
				Ok(false)
			}
			result => result,
		}
	}

	fn matches(&self, invocation: &[u8; 32], bytes: &[u8]) -> Result<bool> {
		// An edit should miss before reading the much larger dependency graph.
		Ok(self
			.inputs
			.probes
			.iter()
			.all(|(path, exists)| RealFileLoader.file_exists(path) == *exists)
			&& self.sources == self.inputs.sources(invocation, None)?
			&& self.key == self.inputs.key(&self.sources, bytes)?)
	}
}

pub struct Image {
	header: Header,
	bytes: Vec<u8>,
}

impl Cache {
	pub fn new(args: &[String], mode: Mode, filter: &crate::Selection<'_>) -> Result<Option<Self>> {
		let Some(dir) = args.windows(2).find(|w| w[0] == "--out-dir") else {
			return Ok(None);
		};
		let tier = match mode {
			Mode::Check => return Ok(None),
			Mode::Test => "mir",
			Mode::Yolo => "yolo",
			Mode::Prove => "prove",
		};
		let mut hash = blake3::Hasher::new();
		hash.update_reader(fs::File::open(env::current_exe()?)?)?;

		hash.update(&postcard::to_allocvec(&(
			rustc_interface::util::version_str!(),
			filter.vango.map(|(key, _)| key),
			env::current_dir()?,
			args,
			filter,
			tier,
		))?);
		let invocation = hash.finalize();
		let name = match filter.vango {
			Some((key, _)) => format!("{}.r2ir", blake3::Hash::from_hex(key)?),
			None => format!("{tier}-{invocation}.r2ir"),
		};
		let path = PathBuf::from(&dir[1]).join(name);
		Ok(Some(Self {
			required: if mode == Mode::Yolo {
				Proof::Yolo
			} else {
				Proof::Checked
			},
			sources: Sources::default(),
			started: SystemTime::now(),
			diagnostics: filter.vango.map(|(_, path)| path.into()),
			path,
			invocation: *invocation.as_bytes(),
		}))
	}

	pub fn load(&self) -> Result<Option<Program>> {
		let data = match fs::read(&self.path) {
			Ok(data) => data,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
			Err(e) => return Err(e.into()),
		};
		let (header, bytes) = postcard::take_from_bytes::<Header>(&data)?;
		if header.proof == self.required && header.valid(&self.invocation, bytes)? {
			io::stderr().write_all(&header.diagnostics)?;
			Ok(Some(postcard::from_bytes(bytes)?))
		} else {
			Ok(None)
		}
	}

	// Snapshot before running the guest. An edit during a long test must
	// never give an old program the key of the edited source.
	pub fn encode(&self, tcx: TyCtxt<'_>, program: &Program) -> Result<Option<Image>> {
		self.image(tcx, postcard::to_allocvec(program)?)
	}

	pub fn prove(&self, tcx: TyCtxt<'_>, image: Image) -> Result<Option<Image>> {
		// Full analysis may track extra inputs beyond the reached bodies.
		// An edit invalidates publication, not the verdict on rustc's snapshot.
		let Some(proven) = self.image(tcx, image.bytes)? else {
			return Ok(None);
		};

		Ok(image.header.valid(&self.invocation, &proven.bytes)?.then_some(proven))
	}

	fn image(&self, tcx: TyCtxt<'_>, bytes: Vec<u8>) -> Result<Option<Image>> {
		let inputs = Inputs::collect(tcx, &self.sources);
		let sources = inputs.sources(&self.invocation, Some(&self.sources))?;
		let key = inputs.key(&sources, &bytes)?;
		// Metadata and macro-tracked paths bypass FileLoader. Only trust
		// their on-disk contents if they predate this compiler session.
		let seen = self.sources.0.lock().unwrap();
		for path in inputs
			.deps
			.iter()
			.chain(inputs.files.iter().filter(|p| !seen.files.contains_key(*p)))
		{
			if fs::metadata(path)?.modified()? >= self.started {
				return Ok(None);
			}
		}
		Ok(Some(Image {
			header: Header {
				proof: Proof::Yolo,
				inputs,
				sources,
				key,
				diagnostics: Vec::new(),
			},
			bytes,
		}))
	}

	pub fn save(&self, mut image: Image, proof: Proof) -> Result<()> {
		if proof != self.required {
			return Err("missing analysis for the requested proof tier".into());
		}
		image.header.proof = proof;
		// Vango directs compiler stderr to this file. Publish it atomically with
		// the image, so even interrupted builds cannot drop a warning on replay.
		if let Some(path) = &self.diagnostics {
			image.header.diagnostics = fs::read(path)?;
			// The scheduler uses these observations to find candidates in vangod.
			// The VM still validates the exact compiler snapshot before every replay.
			let inputs = &image.header.inputs;
			fs::write(
				path.with_extension("inputs"),
				serde_json::to_vec(&(&inputs.files, &inputs.probes, &inputs.vars))?,
			)?;
		}
		let mut data = postcard::to_allocvec(&image.header)?;
		data.extend(image.bytes);
		let temp = self.path.with_extension(format!("{}.tmp", std::process::id()));
		// YOLO stops after expansion, before rustc creates the output directory.
		if let Some(dir) = self.path.parent() {
			fs::create_dir_all(dir)?;
		}
		fs::write(&temp, data)?;
		fs::rename(temp, &self.path)?;
		Ok(())
	}
}
