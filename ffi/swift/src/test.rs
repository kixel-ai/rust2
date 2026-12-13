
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
	@inlinable nonisolated(nonsending) public func get() async throws -> Swift.Int {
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
