use super::{RUNTIME, TAKEN, inlinable};

const STD: &str = include_str!("../runtime/std.swift");

/// Each member a body may name crosses: functions and computed properties inline,
/// internal storage and types are usable from them, and code, protocols, public
/// storage, and what the generator marks itself stay as written.
#[test]
fn inlinable_marks_members() {
	let swift = "\
public struct A: ~Copyable {
	let handle: OpaquePointer?
	public let name: Swift.String
	private var count = 0
	var size: Swift.Int { 1 }
	public var bytes: Swift.Int {
		let n = size
		return n
	}

	init(raw: OpaquePointer?) {
		handle = raw
	}

	deinit {
		free(handle)
	}

	@usableFromInline consuming func _end() {
		discard self
	}

	/// A call {in braces.
	nonisolated(nonsending) public func get() async throws -> Swift.Int {
		let x = { () -> Int in 1 }()
		return x
	}
}

public protocol P: Sendable {
	func call() -> Swift.Int
}

enum Native {
	struct Handle {
		static let slots: UnsafeMutablePointer<Int> = {
			let count = 1
			return .allocate(capacity: count)
		}()
	}
}

public func top() {}
";
	let want = "\
public struct A: ~Copyable {
	@usableFromInline let handle: OpaquePointer?
	public let name: Swift.String
	@usableFromInline var count = 0
	@inlinable var size: Swift.Int { 1 }
	@inlinable public var bytes: Swift.Int {
		let n = size
		return n
	}

	@inlinable init(raw: OpaquePointer?) {
		handle = raw
	}

	deinit {
		free(handle)
	}

	@usableFromInline consuming func _end() {
		discard self
	}

	/// A call {in braces.
	nonisolated(nonsending) public func get() async throws -> Swift.Int {
		let x = { () -> Int in 1 }()
		return x
	}
}

public protocol P: Sendable {
	func call() -> Swift.Int
}

@usableFromInline enum Native {
	@usableFromInline struct Handle {
		@usableFromInline static let slots: UnsafeMutablePointer<Int> = {
			let count = 1
			return .allocate(capacity: count)
		}()
	}
}

@inlinable public func top() {}
";
	assert_eq!(inlinable(swift), want);
}

/// A body whose cost is past what a direct call saves stays out of the module's interface,
/// but for one only its consumer can specialize or one marked to inline.
#[test]
fn outlined_bodies() {
	let line = "\tlet n_ = 1\n";
	let body = |head: &str, lines: usize| format!("{head} {{\n{}}}\n", line.repeat(lines));
	let arena = |head: &str| format!("{head} {{\n\tlet a_ = Native.Arena(\"f\")\n}}\n");
	for (from, to) in [
		(body("public func f()", 12), body("@inlinable public func f()", 12)),
		(body("public func f()", 13), body("public func f()", 13)),
		(body("private func f()", 13), body("@usableFromInline func f()", 13)),
		(
			body("public func f<T>(_ t: T)", 13),
			body("@inlinable public func f<T>(_ t: T)", 13),
		),
		(
			body("public func f(_ t: some P)", 13),
			body("@inlinable public func f(_ t: some P)", 13),
		),
		(
			body("@inline(__always) public func f()", 13),
			body("@inline(__always) @inlinable public func f()", 13),
		),
		(
			body("@inline(never) func f()", 1),
			body("@inline(never) @usableFromInline func f()", 1),
		),
		(
			body("public func f() async -> Int", 1),
			body("public func f() async -> Int", 1),
		),
		(arena("public func f()"), arena("public func f()")),
		(
			arena("public func f<T>(_ t: T)"),
			arena("@inlinable public func f<T>(_ t: T)"),
		),
	] {
		assert_eq!(inlinable(&from), to);
	}
}

/// rust2-std's Swift is as `inlinable` writes it, so a binding's call into it inlines as
/// one into the binding's own runtime does.
#[test]
fn std_inlinable() {
	assert!(inlinable(STD) == STD, "std.swift lacks a mark inlinable gives");
}

/// Each type the runtime and rust2-std declare at their top level, and each protocol one
/// conforms to, is a name no export may take, as either would clash with or shadow it.
#[test]
fn runtime_names_taken() {
	for line in RUNTIME.lines().chain(STD.lines()) {
		let Some(decl) = [
			"public struct ",
			"public final class ",
			"public enum ",
			"public protocol ",
		]
		.iter()
		.find_map(|kind| line.strip_prefix(kind)) else {
			continue;
		};
		let decl = decl.trim_end_matches('{').trim();
		// A generic's parameters, such as `NonZero<T: Swift.FixedWidthInteger>`, name it
		// no further; the type is its name before them.
		let decl = match decl.split_once('<') {
			Some((name, rest)) => name.to_string() + rest.split_once('>').expect("a generic closes").1,
			None => decl.to_string(),
		};
		let (name, conforms) = decl.split_once(':').unwrap_or((&decl, ""));
		let names = std::iter::once(name).chain(conforms.split(','));
		// A qualified name, such as `Swift.Error`, cannot clash, nor can a suppressed
		// protocol, such as `~Copyable`.
		let clashes = |n: &&str| !n.is_empty() && !n.starts_with(['@', '~']) && !n.contains('.');
		for name in names.map(str::trim).filter(clashes) {
			assert!(TAKEN.contains(&name), "the runtime's `{name}` is not in TAKEN");
		}
	}
}

#[test]
fn reserves_only_generated_borrow_protocols() {
	fn object(name: &str) -> rust2_ir::ir::Object {
		use rust2_ir::SourceSpan;
		use rust2_ir::ir::{Home, Object, On, Traits};
		Object {
			path: vec!["ns".into(), name.into()],
			shown: vec!["ns".into(), name.into()],
			home: Home {
				krate: "ns".into(),
				outside: 1,
			},
			args: vec![],
			span: SourceSpan::DUMMY,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			sync: true,
			send: true,
			copy: false,
			shared: false,
			trivial_drop: false,
			lifetimes: 0,
			methods: vec![],
			traits: Traits::default(),
			variants: vec![],
			foreign: false,
			opaque: None,
		}
	}

	let mut api = rust2_ir::ir::Api::of(vec![]);
	api.objects = ["Key", "KeyRef", "OtherRef", "OtherRefMut"].map(object).into();
	let abi = super::Abi::new(&api, "ns");
	let names = super::generate(&abi, "", 0).unwrap().names;
	assert_eq!(names["type ns::KeyRef"], "KeyRef_");
	assert_eq!(names["type ns::OtherRef"], "OtherRef");
	assert_eq!(names["type ns::OtherRefMut"], "OtherRefMut");
}

#[test]
fn limited_value_conversions_check_the_target() {
	use rust2_ir::SourceSpan;
	use rust2_ir::ir::{Api, Home, On, Record, Traits, Type};

	let mut api = Api::of(vec![]);
	api.targets.push("other".into());
	api.records.push(Record {
		path: vec!["ns".into(), "Page".into()],
		shown: vec!["ns".into(), "Page".into()],
		home: Home {
			krate: "ns".into(),
			outside: 1,
		},
		args: vec![],
		span: SourceSpan::DUMMY,
		on: On(2),
		docs: String::new(),
		deprecated: None,
		fields: vec![],
		tuple: false,
		methods: vec![],
		traits: Traits {
			clone: true,
			..Traits::default()
		},
		opaque: None,
		sizes: Default::default(),
	});
	let mut abi = super::Abi::new(&api, "ns");
	abi.values.insert("ns_Page".into(), Type::Record(0));
	let swift = super::generate(&abi, "", 0).unwrap().swift;
	for (method, call) in [("asRef", "as_ref"), ("asMut", "as_mut"), ("clone", "clone_ref")] {
		let before = swift.split_once(&format!("ns_Page_{call}(")).unwrap().0;
		let body = before.rsplit_once("public func ").unwrap().1;
		assert!(body.starts_with(&format!("{method}() throws")), "{body}");
		assert!(body.contains(&format!("try Native.on(2, \"{method}\")")), "{body}");
	}
}
