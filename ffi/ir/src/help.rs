//! What to change in a facade to clear each refusal: the `help:` note of its error.
//!
//! Keyed by the refusal's construct, the name the census ranks it by. `of` is total over
//! every construct that refuses an item, which a test checks against the collector's source.

/// The construct of another crate's type named both by value and in an `Arc`, whose handle
/// holds the `Arc`.
pub const BOTH: &str = "another crate's type both by value and in an Arc";

/// The construct of an instance nesting generic types deeper than any type the API spells.
pub const DEEPER: &str = "instance deeper than any type the API spells";

/// The construct of an instance inference missed: a bug in the exporter, not the crate.
pub const NOT_INFERRED: &str = "instance not inferred";

/// The construct of a borrow a function returns that only C's `std_ref` carries, which every
/// binding still on lent handles refuses.
pub const STD_REF: &str = "borrowed object only C's std_ref carries";

/// What C can never hold: left out and listed in the census rather than refused, since
/// exporting it would need constructors or returns the crate has no use for.
pub const UNHELD: [&str; 5] = [
	"object no export returns",
	"value no export returns",
	"generic type no export instantiates",
	"type C never holds",
	UNMET,
];

/// The construct of a type parameter bounded by another crate's trait that no export
/// implements and C cannot: no value C holds could be passed for it.
pub const UNMET: &str = "bound no type C holds meets";

/// The note for `construct`, or none for one that is no refusal of the facade: a left-out item
/// the census lists, or the exporter's own bug.
pub fn of(construct: &str) -> Option<&'static str> {
	Some(match construct {
		// Items.
		"re-export of a whole crate" => {
			"re-export the crate's items with `pub use dep::*;`, or wrap the few types a signature needs in types of your own"
		}
		"re-export of the standard library's item" => {
			"name the standard library's type in signatures, where it maps by role, instead of re-exporting it"
		}
		"macro" => "export a function that does what the macro does, or mark the macro `#[doc(hidden)]`",
		"static" => "export a function returning the value, or a `const`",
		"item kind" => "export a function, type, trait, or constant that wraps it, or mark it `#[doc(hidden)]`",
		"doc(hidden) type" => "remove `#[doc(hidden)]` from the type, or mark this item `#[doc(hidden)]` too",
		"discriminant outside `i32`" => "give each variant a discriminant within `i32`, as a C enum holds",
		"non-exhaustive variant" => "remove `#[non_exhaustive]` from the variant, since a binding lists every field",

		// Types.
		"union" => "use a struct or an enum",
		"unsized type" => {
			"pass `&str` or `&[T]` instead, or return an owned `String` or `Vec<T>`; a struct whose last field is unsized needs a sized form"
		}
		"recursive value" => {
			"hold the child behind an `Arc`, or make the type an object by giving it a private field, so it is no value that holds itself"
		}
		"generic type" => "give the trait no type parameters, since only a trait C can implement exports",
		"type argument" => {
			"instantiate it at types that map, such as integers, `String`, or an exported type; `&str`, `Cow`, and other borrows do not"
		}
		"instance holding an instance of a type inside it" => {
			"do not nest the generic type in itself at a deeper instance, as `Cell<Cell<u8>>` does"
		}
		DEEPER => {
			"spell the instance in a signature of its own, such as a function returning it, or stop nesting generic types in a method's signature"
		}
		"unmet bound of the instance" | "unmet bound" => {
			"implement the bound for the type, or loosen it; an instance exports only where every bound holds"
		}
		"const argument" => "use a `bool` or an integer below 128 bits for a const argument",
		"const generic" => {
			"pass the const parameter to a generic type in the signature, so each instance an export names supplies its values"
		}
		"constant type" | "constant value" => {
			"export a `bool` or an integer below 128 bits, a value that evaluates at compile time, or a function returning the value"
		}
		"type" => "use a type the README's rules table maps, or wrap it in one of your own",
		"Cow other than a returned string or numeric slice" => {
			"take a reference or an owned value instead, and return `Cow` only for `str` or slices of fixed-width numbers"
		}
		"Cow a future returns inside a collection" => {
			"return the `Cow` itself, in an `Option`, or in a tuple, or collect owned `String`s or `Vec<u8>`s instead"
		}
		"Cow a future returns in its error" => {
			"make the future's error `Cow<str>`, which crosses as its message, or an owned value"
		}
		"128-bit integer" => "use `u128`, which exports, or an integer of 64 bits or fewer",
		"NonZero" => "use `NonZero` of an integer of 64 bits or fewer",
		"Range" | "Bound" => "use `Range` or `Bound` of an integer of 64 bits or fewer",
		"never type" => "return `()`, or no value, instead of `!`",
		"raw pointer" => "take a reference, `Vec<u8>`, or `&[u8]`, or wrap the pointer in a safe type of your own",
		"function value" => "take a generic `impl Fn(..)` instead of a function pointer or a closure's type",
		"opaque type" => {
			"return a named type, or an `impl Trait` hiding an exported object that captures no borrow, as `+ use<>` ensures"
		}
		"type parameter" => {
			"bound it by a trait the exporter maps, such as `Into<String>`, `AsRef<str>`, `Fn(..)`, or `Read + Seek`, or take a concrete type"
		}
		"generic parameter" => {
			"bound it by a trait the exporter maps, such as `Into<String>`, `AsRef<str>`, `Fn(..)`, or `IntoIterator`, or one of the crate's own traits, or take a concrete type"
		}
		"foreign type" => {
			"use a type that maps, such as `Vec` for an iterator, or wrap it in a type of your own whose methods take and return mapped types"
		}
		"refused type" => "fix the refusal of the type it names first, or use a type that exports",
		"type not reachable from the crate root" => {
			"re-export the type with `pub use` from the root, or make it public in its own crate"
		}
		"instance holding a foreign future" => {
			"take the future C implements as a parameter, or make the instance own no future"
		}
		"object in a value" => {
			"hold a `Copy` handle, or make the containing type an object by giving it a private field"
		}
		"Arc" => {
			"take an `Arc` of a type that is `Send` and `Sync` and maps, or the type itself, which C holds as an `Arc` already"
		}
		"Arc of an object that is not Send and Sync" => {
			"make the object `Send` and `Sync`, since a handle sharing an `Arc` may cross threads, or take or return the object itself"
		}
		"Arc inside a value taken" => {
			"take `&T`, or the `Arc` by value as a parameter of its own, or return it, since C lends a handle only by itself"
		}
		"&mut of another crate's Arc" => {
			"take `&Arc<T>`, or the `Arc` by value, since an opaque handle cannot be replaced in place"
		}
		"another crate's type both by value and in an Arc" => {
			"name the type one way across the facade's signatures, behind an `Arc` or by value"
		}
		"Pin" => "take `Pin<&mut F>` only of a future in a poll, or take the value unpinned",
		"Waker outside a parameter or a return" => {
			"take or return a `Waker` only as a parameter or a return, not in a field or a collection"
		}
		"Context outside a return or a polled parameter" => {
			"take `&mut Context` as the parameter of a function returning `Poll`, or take a `Waker`"
		}
		"nested Option of a reference" => {
			"take the inner `Option` owned, or by `&Option<T>`, since an option inside another crosses as a value of its own"
		}
		"Result of references" => {
			"take an owned `Result`, or only return the references: C lends nothing inside a `Result`"
		}
		"hash collection of a hasher other than RandomState" => {
			"use the default `RandomState` hasher, which the binding's own collection replaces, or a `BTreeMap` or `BTreeSet`"
		}
		"foreign future's output C cannot hand over" => {
			"make the future's output an owned value, such as an integer, `String`, a record, or an object, or a `Result` of them, which C hands Rust as a parameter taken by value"
		}
		"foreign future's output holding another crate's type" => {
			"wrap the other crate's type in a type of this crate, which the future outputs instead: the glue names a future's output, and never another crate's type a handle holds"
		}
		"foreign future's output that is not Send" => {
			"make the future's output `Send`, or output a `Send` value Rust makes it from: the foreign side makes the value on its own thread, and Rust takes it on the one that polls"
		}
		"foreign future a callback takes" => {
			"take the future in an exported function instead: a callback C implements gets nothing to poll"
		}
		"Box<dyn Any> but as a foreign future's output" => {
			"return a concrete type, and fix no future's output as one, by a bound or a boxed future's type; `Box<dyn Any + Send + Sync>` crosses only as the output of a future input's type parameter that its bounds leave free, which the returned future produces whole or as its `Result`'s value"
		}
		"future whose output another future's bound names" => {
			"drop the bound equating the outputs and return one input's, as `B::Output`: each future input's output is its own type"
		}
		"unit outside a return" => "leave `()` out of fields, collections, and options, or use a `bool`",
		"array of unknown length" => "write the length as a literal, not a const generic parameter",
		"empty array" => "remove the zero-length array, which C cannot hold",
		"array too long" => "take a slice, `&[u8]`, instead of an array this long",
		"boxed slice of bytes" => "use `Vec<u8>` or `bytes::Bytes` instead of `Box<[u8]>`",
		"boxed slice of references"
		| "array of references"
		| "Vec of references"
		| "slice of references"
		| "collection of references"
		| "iterator of references"
		| "tuple of references" => {
			"take owned items, or only return the references: C lends nothing inside a collection, tuple, or iterator"
		}
		"collection not built from its items" => {
			"the collection must build from its items, which a `BTreeSet` or `BTreeMap` of a type without `Ord`, such as `f64`, cannot: key it by an ordered type, or take a `Vec<T>` and build the collection inside the facade"
		}
		"trait object" => {
			"take a generic `impl Trait` or an `Arc<dyn Trait>` of one of the crate's traits C can implement, or a closure `impl Fn(..)`"
		}
		"reference field" => "make the field owned, a `String`, `Vec<T>`, or `Arc<T>`, since a field holds no borrow",
		"reference to a handle inside a value" => {
			"take the object as `&T` itself, not inside an `Option` or a `Box`, which move it out of the caller's handle"
		}
		STD_REF => {
			"return a shared borrow of `&self` alone, which a lent handle carries, or make the object `Clone`, whose borrowed return crosses as a clone, until every binding takes a `std_ref`"
		}
		"borrowed return that is not Clone" => {
			"return an owned value or a `Clone` type, since a borrowed return crosses as a clone"
		}
		"lent unaligned field" => {
			"make the field `Clone` or a type aligned within the packing, or take `repr(packed)` off the struct, since rustc refuses a reference to an unaligned field and a handle cannot be lent from a copy"
		}
		"unaligned interior-mutable field" => {
			"hold the field behind an `Arc<T>` or a `Box<T>`, or take `repr(packed)` off the struct, since copying out an atomic or `Cell` unaligned would race a write through `&self`"
		}
		"&mut of a slice" => {
			"take `&[u8]` and return the changed `Vec<u8>`, or hold the buffer in an object; C lends no buffer mutably"
		}
		"reader not lent as &mut" => "take the reader as `&mut R`",
		"'static borrow" => {
			"take an owned value, such as a `String` or an `Arc<T>`, where the handle keeps it; only `&str` and `&[u8]` may be kept"
		}
		"reference inside a parameter" => {
			"take the reference as the whole parameter, or as `Some` of an `Option`, and an owned value inside a `Box` or a struct"
		}
		"returned object that borrows" => {
			"return an owned object that borrows nothing, or a guard of a `&mut self` method borrowing the receiver alone"
		}
		"lent object that borrows" => {
			"name no lifetime on the lent type, or fix it to `'static`, since a handle holds it at `'static`"
		}
		"returned borrow of a value written back" => {
			"return an owned value, or make the type an object by giving it a private field, so `&mut self` writes nothing back"
		}

		// Functions.
		"unsafe fn" | "C-variadic function" | "uncallable ABI" => {
			"make it safe, or export a safe function that checks the preconditions and calls it"
		}
		"`&mut self` of a value"
		| "`&mut self` of a value in a future"
		| "`&mut self` of a value beside a JNI value" => {
			"take `&self`, or return the changed value instead of mutating it, or make the type an object by giving it a private field"
		}
		"`&mut self` of a value holding a handle" => {
			"take `&self` and return the changed value, or make the type an object by giving it a private field, since a handle the caller holds cannot be written back"
		}
		"`&mut self` of a value returning a Result" => {
			"return the changed value with the result, or make the type an object by giving it a private field, since a failure would lose the change"
		}
		"&mut of a value inside an Option" => "take the `&mut` value directly, not inside an `Option`",
		"&mut of a value in a callback" | "&mut of a value in a future" => {
			"take the value by value and return the changed one, or hold it in an object changed through `&self`"
		}
		"&mut of a value beside a JNI value" => {
			"take the value by value and return the changed one, or drop the JNI value"
		}
		"receiver" => "take `self`, `&self`, or `&mut self`",
		"several task parameters" => "take one `Context` or one waiter, not several",
		"Poll with no Context or waiter parameter" => {
			"take a `&mut Context`, or a waiter, which a poll registers its wake through"
		}
		"borrowed Poll" => "return an owned `Poll<T>` that borrows nothing from its arguments",
		"Context of a function returning a future" => {
			"take a `Context` only in a function returning `Poll`; a function returning a future makes its own"
		}
		"borrowing output of a future from a function that is not async" => {
			"make it an `async fn`, or return an output that borrows nothing"
		}
		"poll taking self by value" => "take `&mut self`, or make the type `Copy`, so each poll can call it again",
		"poll's parameter taken by value that is not Copy" => {
			"take it by reference, or make it `Copy`, since each poll calls the function again"
		}
		"iterator of borrows in a future or callback" => {
			"take `Vec<T>` or `impl IntoIterator<Item = T>` of owned items, which the future or callback may keep"
		}
		"iterator in a callback" => "take a `Vec<T>` or a slice, not an iterator",
		"reader lent to a future" => "read the bytes first, and pass them as `Vec<u8>`",
		"JNI value in a callback" | "JNI value lent to a future" => {
			"take JNI's `&mut Env` and `JObject` in a plain function, which Kotlin calls, not in a callback or a future"
		}
		"several JNI envs" => "take one `&mut jni::Env`",
		"JObject with no &mut jni::Env" => "take a `&mut jni::Env` beside the `JObject`",
		"JNI type other than a parameter's &mut Env or JObject" => {
			"take only `&mut jni::Env` or `JObject` of jni's types, and as a parameter"
		}
		"rust2-web-host type other than Js" => {
			"take or return `rust2_web_host::Js<C>`, and keep a `JsHandle`, `JsRef`, or `JsPromise` inside the crate"
		}
		"JavaScript object other than a parameter or a return" => {
			"take `Js<C>` or `&Js<C>` as a parameter, or return `Js<C>`, rather than holding it in a field, an `Option`, a collection, or an error"
		}
		"JavaScript class of no constant name" => {
			"name the class with `rust2_web_host::class!`, or implement `Class` with a constant `NAME`"
		}
		"JavaScript class of no constant close" => "leave `Class::CLOSE` its default, or set it to a constant `bool`",
		"JavaScript class name that is no identifier" => {
			"set `Class::NAME` to the name of the global constructor, such as `\"ReadableStream\"`"
		}
		"Promise as a future's output" => {
			"return the `Js<Promise>` from a plain function, or await it with `JsPromise` and return its value"
		}
		"JavaScript object in a callback" => {
			"take or return the `Js<C>` in a plain function, which the web binding exports, not in a callback trait every binding implements"
		}
		"callback bound" => "fix the refusal of the trait it names first, or take a concrete type",
		"ambiguous conversion" => {
			"convert from one of the sources, as `&str` and `String` are one value, not both a `String` and a `Vec<u8>`, which C passes alike"
		}
		"growing conversion" => "break the chain of `From` impls, which names ever more types",
		"closure type taken twice" => "take the closure's type once, with a type parameter for each closure",
		"closure bound" => {
			"bound the closure by `Fn`, `FnMut`, or `FnOnce` alone, besides `Send`, `Sync`, and a lifetime"
		}
		"closure signature" => {
			"take a `bool`, integer, `String`, opaque value, or object by reference (parameters only), and return a scalar, `String`, opaque value or owned `Send` record, optionally wrapping the value or record in `Option` and any return in `Result<_, String>`"
		}
		"reader bound" => "bound the reader by `Read` and `Seek` alone",
		"reader kept past the call" => "do not return or keep the reader, which C lends only for the call",

		// Traits.
		"unsafe trait" => "make the trait safe, or take an exported type instead of the trait",
		"trait with a blanket impl" => {
			"implement the trait for the types it covers, not for every `T`, so C's implementation cannot clash"
		}
		"supertrait" => "drop the supertrait, which only a marker such as `Send` or `Sync` may be",
		"async trait method" => "return the value directly, since C implements no async method",
		"callback signature" => {
			"take and return values C passes, such as integers, `String`, and objects by reference, and return no `Result` or `Future`"
		}
		"trait method without &self" => "take `&self` or `&mut self`, which C calls its implementation through",
		"associated type" | "associated const" => {
			"move it into the methods' signatures or a function, since C implements methods alone"
		}

		// The Swift binding's.
		"optional borrowed objects past what Swift overloads" => {
			"take at most two optional borrowed objects, or split the function, or group them into a record"
		}
		"error holding an object Swift cannot copy" => {
			"hold values, a `String`, or a `Copy` handle in the error, since `Swift.Error` must be copyable"
		}
		_ => return None,
	})
}
