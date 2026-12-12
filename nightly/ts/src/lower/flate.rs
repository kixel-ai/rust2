//! flate2's `Compress` and `Decompress`, which translation maps to streams of zlib-rs
//! compiled to WASM, `rs/flate.ts`'s, so a translation compresses and inflates byte for byte
//! as its Rust does with flate2's `zlib-rs` backend. Their constructors, `reset`, totals,
//! `compress`, and `decompress` map; flate2's errors, `Status`, `Compression`, and flushes
//! translate from its source, so its errors print as its own do. The rest of the two
//! types' API, and any other backend, is refused where it is called. A translation that
//! reaches one is written with the module, which [`crate::config::env::FLATE`] names.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Span;

use super::body::Body;
use super::library::Call;
use crate::config::env;
use crate::ts::{Expr, Stmt};

/// One of flate2's streams, which JS keeps as `rs/flate.ts`'s class of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stream {
	Compress,
	Decompress,
}

impl Stream {
	/// The stream `did` is, if it is one of flate2's.
	pub(crate) fn of(tcx: TyCtxt<'_>, did: DefId) -> Option<Self> {
		if did.is_local() || tcx.crate_name(did.krate).as_str() != "flate2" || tcx.def_kind(did) != DefKind::Struct {
			return None;
		}
		match tcx.item_name(did).as_str() {
			"Compress" => Some(Self::Compress),
			"Decompress" => Some(Self::Decompress),
			_ => None,
		}
	}

	fn of_ty(tcx: TyCtxt<'_>, ty: Ty<'_>) -> Option<Self> {
		match ty.kind() {
			ty::Adt(adt, _) => Self::of(tcx, adt.did()),
			_ => None,
		}
	}

	/// Its class in `rs/flate.ts`.
	pub(crate) fn class(self) -> &'static str {
		match self {
			Self::Compress => "FlateCompress",
			Self::Decompress => "FlateDecompress",
		}
	}

	fn name(self) -> &'static str {
		match self {
			Self::Compress => "Compress",
			Self::Decompress => "Decompress",
		}
	}
}

/// Whether `did` is one of the streams, or a function or impl of one, which the mapping
/// stands in for or refuses.
pub(crate) fn mapped(tcx: TyCtxt<'_>, did: DefId) -> bool {
	if did.is_local() || tcx.crate_name(did.krate).as_str() != "flate2" {
		return false;
	}
	if let Some(imp) = tcx
		.opt_parent(did)
		.filter(|&imp| matches!(tcx.def_kind(imp), DefKind::Impl { .. }))
	{
		return Stream::of_ty(tcx, tcx.type_of(imp).instantiate_identity().skip_norm_wip()).is_some();
	}
	Stream::of(tcx, did).is_some()
}

/// A call of a function of one of the streams, or of a std trait's on one: its mapping, or a
/// refusal. `None` if it is no such call.
pub(crate) fn call<'tcx>(
	b: &mut Body<'_, '_, 'tcx>,
	call: &Call<'tcx>,
	args: Vec<Expr>,
	out: &mut Vec<Stmt>,
) -> Option<Expr> {
	let tcx = b.t.tcx;
	let self_ty = match tcx.trait_of_assoc(call.def_id) {
		Some(_) => call.args.types().next()?.peel_refs(),
		None => {
			let imp = tcx.inherent_impl_of_assoc(call.def_id)?;
			tcx.type_of(imp).instantiate_identity().skip_norm_wip()
		}
	};
	let stream = Stream::of_ty(tcx, self_ty)?;
	let span = call.span;
	let name = tcx.item_name(call.def_id);
	let name = name.as_str();
	if let Some(tr) = tcx.trait_of_assoc(call.def_id) {
		return Some(b.err(
			span,
			format!(
				"`{}::{name}` of `flate2::{}`, which its WASM stream does not support",
				tcx.def_path_str(tr),
				stream.name()
			),
		));
	}
	if let Some(why) = backend(tcx, self_ty) {
		return Some(b.err(span, why));
	}
	if name == "new"
		&& let Err(why) = module(b)
	{
		return Some(b.err(span, why));
	}
	let mut args = args.into_iter();
	let mut arg = || args.next().expect("an argument");
	let rs = Expr::rs;
	Some(match (stream, name) {
		(Stream::Compress, "new") => {
			let (compression, zlib_header) = (arg(), arg());
			let level = level(b, call, compression, span, out);
			let mut made = vec![level, zlib_header];
			// Where flate2's backend asserts the level, which a hook reads.
			if b.t.hooked {
				made.push(match assertion(tcx, self_ty) {
					Some(at) => at,
					None => b.err(
						span,
						"flate2's `Compress::new`, in a program with a panic hook, whose backend's compiled code shows no one assertion of its level",
					),
				});
			}
			rs("flateCompressNew", made)
		}
		(Stream::Decompress, "new") => rs("flateDecompressNew", vec![arg()]),
		(Stream::Compress, "reset") => rs("flateReset", vec![arg()]),
		(Stream::Decompress, "reset") => rs("flateReset", vec![arg(), arg()]),
		(_, "total_in") => rs("flateTotalIn", vec![arg()]),
		(_, "total_out") => rs("flateTotalOut", vec![arg()]),
		(Stream::Compress, "compress") | (Stream::Decompress, "decompress") => {
			let (f, input, output, flush) = (arg(), arg(), arg(), arg());
			let ret = b.t.sig(call.def_id, call.args).output();
			let ty::Adt(_, result) = ret.kind() else {
				unreachable!("flate2's streams return a `Result`")
			};
			let (status, error) = (result.type_at(0), result.type_at(1));
			let mut made = vec![f, input, output, flush];
			match errors(b, stream, status, error, span) {
				Ok(makers) => made.extend(makers),
				Err(why) => return Some(b.err(span, why)),
			}
			rs("flateRun", made)
		}
		_ => {
			return Some(b.err(
				span,
				format!(
					"`flate2::{}::{name}`, which its WASM stream does not support: only new, reset, total_in, total_out, and {} map",
					stream.name(),
					match stream {
						Stream::Compress => "compress",
						Stream::Decompress => "decompress",
					}
				),
			));
		}
	})
}

/// Record the WASM module the program's streams run, which the translation is written with,
/// or why there is none: [`env::FLATE`] names the directory of its binding and `.wasm`. A
/// census writes no module, so needs none.
fn module(b: &mut Body<'_, '_, '_>) -> Result<(), String> {
	if b.t.census || b.t.program.flate.is_some() {
		return Ok(());
	}
	let missing = format!(
		"flate2's streams run zlib-rs's WASM module, whose directory {}, which the ts justfile's flate recipe builds and prints, names",
		env::FLATE
	);
	let dir = std::env::var_os(env::FLATE)
		.filter(|dir| !dir.is_empty())
		.ok_or_else(|| format!("{missing}: it is not set"))?;
	// Absolute already: the CLI resolved it, as cargo runs this wrapper elsewhere.
	let dir = std::path::PathBuf::from(dir);
	for file in ["index.ts", crate::program::FLATE_WASM] {
		if !dir.join(file).is_file() {
			return Err(format!("{missing}: {} holds no {file}", dir.display()));
		}
	}
	b.t.program.flate = Some(dir);
	Ok(())
}

/// Why flate2's backend, which the field of `stream`, a `Compress` or `Decompress`, holds,
/// is not zlib-rs's, which the WASM module runs, if it is not.
fn backend<'tcx>(tcx: TyCtxt<'tcx>, stream: Ty<'tcx>) -> Option<String> {
	let ty::Adt(adt, args) = stream.kind() else {
		return Some("flate2's stream is not a struct".into());
	};
	let field = adt.non_enum_variant().fields.iter().next()?;
	let ty::Adt(inner, _) = field.ty(tcx, *args).skip_norm_wip().kind() else {
		return Some("flate2's stream holds no backend's".into());
	};
	let module = tcx.def_path_str(tcx.parent(inner.did()));
	if module != "flate2::ffi::zlib_rs" {
		return Some(format!(
			"flate2's `{module}` backend, which translation does not run: it runs zlib-rs, which flate2's `zlib-rs` feature selects without its C zlib features, as WASM"
		));
	}
	zlib_rs_version(tcx)
}

/// Why the program's zlib-rs is not the version the WASM module runs, which the facade's
/// lockfile pins, if it is not: a registry crate's source is under `zlib-rs-<version>`.
fn zlib_rs_version(tcx: TyCtxt<'_>) -> Option<String> {
	let pinned = pinned_zlib_rs();
	let krate = tcx
		.crates(())
		.iter()
		.find(|&&krate| tcx.crate_name(krate).as_str() == "zlib_rs")?;
	let file = tcx.sess.source_map().span_to_filename(tcx.def_span(krate.as_def_id()));
	let file = file
		.display(rustc_span::RemapPathScopeComponents::DIAGNOSTICS)
		.to_string();
	let version = crate::program::slashed(std::path::Path::new(&file))
		.split('/')
		.find_map(|dir| dir.strip_prefix("zlib-rs-").map(str::to_string));
	match version {
		Some(version) if version == pinned => None,
		Some(version) => Some(format!(
			"zlib-rs {version}, which translation does not run: its WASM module is zlib-rs {pinned}"
		)),
		None => Some(format!(
			"zlib-rs from {file}, whose version translation cannot tell: its WASM module is zlib-rs {pinned}, from a registry"
		)),
	}
}

/// The zlib-rs version `nightly/ts/flate`'s lockfile pins, which the WASM module is built from.
fn pinned_zlib_rs() -> &'static str {
	// By line, which strips a Windows checkout's `\r`.
	let mut lines = include_str!("../../flate/Cargo.lock").lines();
	lines
		.find(|line| *line == "name = \"zlib-rs\"")
		.expect("the facade's lockfile pins zlib-rs");
	lines
		.next()
		.and_then(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
		.expect("a version after its name")
}

/// `Compression::level` of `compression`, the level `Compress::new` takes.
fn level<'tcx>(
	b: &mut Body<'_, '_, 'tcx>,
	call: &Call<'tcx>,
	compression: Expr,
	span: Span,
	out: &mut Vec<Stmt>,
) -> Expr {
	let tcx = b.t.tcx;
	let ty = b.t.sig(call.def_id, call.args).inputs()[0];
	let level = match ty.kind() {
		ty::Adt(adt, args) => tcx
			.inherent_impls(adt.did())
			.iter()
			.flat_map(|&imp| tcx.associated_items(imp).in_definition_order())
			.find(|item| item.is_fn() && item.name().as_str() == "level")
			.map(|item| (item.def_id, *args)),
		_ => None,
	};
	match level {
		Some((def_id, args)) => b.call_def(def_id, args, vec![compression], span, out),
		None => b.err(span, "flate2's `Compression` without a `level`"),
	}
}

/// Where flate2's zlib-rs backend asserts the level of a `Compress` it makes, as a hook
/// reads it: the one panic of its `DeflateBackend::make`.
fn assertion<'tcx>(tcx: TyCtxt<'tcx>, stream: Ty<'tcx>) -> Option<Expr> {
	let ty::Adt(adt, args) = stream.kind() else {
		return None;
	};
	let field = adt.non_enum_variant().fields.iter().next()?;
	let ty::Adt(deflate, _) = field.ty(tcx, *args).skip_norm_wip().kind() else {
		return None;
	};
	let make = tcx
		.trait_impls_in_crate(deflate.did().krate)
		.iter()
		.filter(|&&imp| {
			matches!(tcx.def_kind(imp), DefKind::Impl { of_trait: true })
				&& matches!(tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind(), ty::Adt(a, _) if a.did() == deflate.did())
		})
		.flat_map(|&imp| tcx.associated_items(imp).in_definition_order())
		.find(|item| item.is_fn() && item.name().as_str() == "make")?;
	super::caller::own_panic(tcx, make.def_id)
}

/// What `rs.flateRun` makes a stream's error of: flate2's `ErrorMessage` of zlib-rs's message,
/// and the function failing with it, and for a `Decompress` the one failing for a dictionary,
/// each flate2's own, for a `Result` of `status`.
fn errors<'tcx>(
	b: &mut Body<'_, '_, 'tcx>,
	stream: Stream,
	status: Ty<'tcx>,
	error: Ty<'tcx>,
	span: Span,
) -> Result<Vec<Expr>, String> {
	let tcx = b.t.tcx;
	let flate2 = error
		.ty_adt_def()
		.map(|adt| adt.did().krate)
		.ok_or("flate2's error is not a struct")?;
	let find = |path: &[&str]| {
		super::bind::resolve_in(tcx, flate2.as_def_id(), path)
			.ok_or_else(|| format!("flate2 without `{}`, which its errors are made by", path.join("::")))
	};
	// The message's own type, which the error's `msg`, or its variant's, holds.
	let message = find(&["ffi", "ErrorMessage"])?;
	let ctor = tcx
		.adt_def(message)
		.non_enum_variant()
		.ctor_def_id()
		.ok_or("flate2's `ErrorMessage` is not a tuple struct")?;
	let gargs = tcx.mk_args(&[status.into()]);
	let mut makers = vec![b.fn_value(ctor, ty::GenericArgs::empty(), span)];
	match stream {
		Stream::Compress => makers.push(b.fn_value(find(&["mem", "compress_failed"])?, gargs, span)),
		Stream::Decompress => {
			makers.push(b.fn_value(find(&["mem", "decompress_failed"])?, gargs, span));
			makers.push(b.fn_value(find(&["mem", "decompress_need_dict"])?, gargs, span));
		}
	}
	Ok(makers)
}
