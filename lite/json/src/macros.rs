/// Defines structs and enums with a static [`Reflect`](crate::Reflect) table beside each.
///
/// Wrap one or more item definitions; each keeps its other attributes, and `#[reflect(...)]`
/// options (see the [crate docs](crate)) are read and removed. Generic items are refused.
///
/// What the codec cannot write exactly is a compile error, such as an unknown option:
///
/// ```compile_fail
/// lite_json::reflect! {
///     struct A { #[reflect(skip_serializing_none)] a: Option<u8> }
/// }
/// ```
///
/// a flattened field that is not an object:
///
/// ```compile_fail
/// lite_json::reflect! {
///     struct A { #[reflect(flatten)] a: String }
/// }
/// ```
///
/// a tuple variant, or a newtype variant holding no object, in an internally tagged enum:
///
/// ```compile_fail
/// lite_json::reflect! {
///     #[reflect(tag = "t")]
///     enum A { B(u8, u8) }
/// }
/// ```
///
/// ```compile_fail
/// lite_json::reflect! {
///     #[reflect(tag = "t")]
///     enum A { B(String) }
/// }
/// ```
///
/// `deny_unknown_fields` beside `flatten`, a conversion in one direction only, or `other` on a
/// variant with fields:
///
/// ```compile_fail
/// lite_json::reflect! {
///     #[reflect(deny_unknown_fields)]
///     struct A { #[reflect(flatten)] a: std::collections::BTreeMap<String, u8> }
/// }
/// ```
///
/// ```compile_fail
/// lite_json::reflect! {
///     #[reflect(from = u8)]
///     struct A(u8);
/// }
/// ```
///
/// ```compile_fail
/// lite_json::reflect! {
///     enum A { #[reflect(other)] B(u8) }
/// }
/// ```
///
/// and a generic item:
///
/// ```compile_fail
/// lite_json::reflect! {
///     struct A<T> { a: T }
/// }
/// ```
#[macro_export]
macro_rules! reflect {
	($($item:tt)*) => {
		$crate::__reflect! { @item [] []; $($item)* }
	};
}

/// [`reflect!`]'s implementation, one muncher keyed by its leading `@` rule.
#[macro_export]
macro_rules! __reflect {
	// ---- Items: split `#[reflect]` options from kept attributes, then dispatch on the item. ----
	(@item [$($o:tt)*] [$($k:tt)*];) => {};
	(@item [$($o:tt)*] [$($k:tt)*]; #[reflect($($a:tt)*)] $($rest:tt)*) => {
		$crate::__reflect! { @item [$($o)* $($a)* ,] [$($k)*]; $($rest)* }
	};
	(@item [$($o:tt)*] [$($k:tt)*]; #[$($a:tt)*] $($rest:tt)*) => {
		$crate::__reflect! { @item [$($o)*] [$($k)* #[$($a)*]]; $($rest)* }
	};
	(@item [$($o:tt)*] [$($k:tt)*]; $vis:vis struct $name:ident { $($body:tt)* } $($rest:tt)*) => {
		$crate::__reflect! { @with_fields (@fields (@struct [$($o)*] [$($k)*] [$vis] $name) [] [] [] []) $($body)* }
		$crate::__reflect! { @item [] []; $($rest)* }
	};
	(@item [$($o:tt)*] [$($k:tt)*]; $vis:vis struct $name:ident ( $($body:tt)* ); $($rest:tt)*) => {
		$crate::__reflect! { @with_fields (@tfields (@tuple_struct [$($o)*] [$($k)*] [$vis] $name) [] [] [] []) $($body)* }
		$crate::__reflect! { @item [] []; $($rest)* }
	};
	(@item [$($o:tt)*] [$($k:tt)*]; $vis:vis struct $name:ident; $($rest:tt)*) => {
		$($k)* $vis struct $name;
		$crate::__reflect! { @container [$name] {unit} {} {} {none} {none}; $($o)* }
		$crate::__reflect! { @item [] []; $($rest)* }
	};
	(@item [$($o:tt)*] [$($k:tt)*]; $vis:vis enum $name:ident { $($body:tt)* } $($rest:tt)*) => {
		$crate::__reflect! { @with_variants (@variants (@enum [$($o)*] [$($k)*] [$vis] $name) [] [] [] []) $($body)* }
		$crate::__reflect! { @item [] []; $($rest)* }
	};

	// ---- Named fields: strip each field's `#[reflect]` options, and pair it with an index. ----
	// State: callback, stripped fields, specs `(index, name, [type], [options])`, current
	// options, current kept attributes, remaining indexes.
	(@fields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[reflect($($a:tt)*)] $($rest:tt)*) => {
		$crate::__reflect! { @fields $cb [$($s)*] [$($d)*] [$($co)* $($a)* ,] [$($ck)*] $ix; $($rest)* }
	};
	(@fields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[$($a:tt)*] $($rest:tt)*) => {
		$crate::__reflect! { @fields $cb [$($s)*] [$($d)*] [$($co)*] [$($ck)* #[$($a)*]] $ix; $($rest)* }
	};
	(@fields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] [($i:tt $b:ident) $($ix:tt)*];
		$fvis:vis $f:ident : $fty:ty $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@fields $cb [$($s)* $($ck)* $fvis $f: $fty,] [$($d)* ($i, $f, [$fty], [$($co)*])] [] [] [$($ix)*]; $($($rest)*)?
		}
	};
	// Past the list, a named struct's fields need no index; a variant's then fail to compile.
	(@fields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] []; $fvis:vis $f:ident : $fty:ty $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@fields $cb [$($s)* $($ck)* $fvis $f: $fty,] [$($d)* (_, $f, [$fty], [$($co)*])] [] [] []; $($($rest)*)?
		}
	};
	(@fields ($($cb:tt)*) [$($s:tt)*] [$($d:tt)*] [] [] $ix:tt;) => {
		$crate::__reflect! { $($cb)* [$($s)*] [$($d)*] }
	};

	// ---- Tuple fields: the same, with a binding name for each. ----
	// Specs: `(index, binding, [type], [options])`.
	(@tfields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[reflect($($a:tt)*)] $($rest:tt)*) => {
		$crate::__reflect! { @tfields $cb [$($s)*] [$($d)*] [$($co)* $($a)* ,] [$($ck)*] $ix; $($rest)* }
	};
	(@tfields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[$($a:tt)*] $($rest:tt)*) => {
		$crate::__reflect! { @tfields $cb [$($s)*] [$($d)*] [$($co)*] [$($ck)* #[$($a)*]] $ix; $($rest)* }
	};
	(@tfields $cb:tt [$($s:tt)*] [$($d:tt)*] [$($co:tt)*] [$($ck:tt)*] [($i:tt $b:ident) $($ix:tt)*];
		$fvis:vis $fty:ty $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@tfields $cb [$($s)* $($ck)* $fvis $fty,] [$($d)* ($i, $b, [$fty], [$($co)*])] [] [] [$($ix)*]; $($($rest)*)?
		}
	};
	(@tfields ($($cb:tt)*) [$($s:tt)*] [$($d:tt)*] [] [] $ix:tt;) => {
		$crate::__reflect! { $($cb)* [$($s)*] [$($d)*] }
	};

	// ---- Index lists, spliced into a muncher's state before its input: field offsets into
	// tuples and binding names (so a struct or variant takes at most 64 fields), and variant
	// indexes (so an enum takes at most 128 variants). ----
	(@with_fields ($($c:tt)*) $($rest:tt)*) => {
		$crate::__reflect! { $($c)* [(0 __0) (1 __1) (2 __2) (3 __3) (4 __4) (5 __5) (6 __6) (7 __7) (8 __8) (9 __9) (10 __10) (11 __11) (12 __12) (13 __13) (14 __14) (15 __15) (16 __16) (17 __17) (18 __18) (19 __19) (20 __20) (21 __21) (22 __22) (23 __23) (24 __24) (25 __25) (26 __26) (27 __27) (28 __28) (29 __29) (30 __30) (31 __31) (32 __32) (33 __33) (34 __34) (35 __35) (36 __36) (37 __37) (38 __38) (39 __39) (40 __40) (41 __41) (42 __42) (43 __43) (44 __44) (45 __45) (46 __46) (47 __47) (48 __48) (49 __49) (50 __50) (51 __51) (52 __52) (53 __53) (54 __54) (55 __55) (56 __56) (57 __57) (58 __58) (59 __59) (60 __60) (61 __61) (62 __62) (63 __63)]; $($rest)* }
	};
	(@with_variants ($($c:tt)*) $($rest:tt)*) => {
		$crate::__reflect! { $($c)* [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 66 67 68 69 70 71 72 73 74 75 76 77 78 79 80 81 82 83 84 85 86 87 88 89 90 91 92 93 94 95 96 97 98 99 100 101 102 103 104 105 106 107 108 109 110 111 112 113 114 115 116 117 118 119 120 121 122 123 124 125 126 127]; $($rest)* }
	};

	// ---- Structs. ----
	(@struct [$($o:tt)*] [$($k:tt)*] [$vis:vis] $name:ident [$($s:tt)*] [$($d:tt)*]) => {
		$($k)* $vis struct $name { $($s)* }
		$crate::__reflect! { @container [$name] {named [$($d)*]} {} {} {none} {none}; $($o)* }
	};
	(@tuple_struct [$($o:tt)*] [$($k:tt)*] [$vis:vis] $name:ident [$($s:tt)*] [$($d:tt)*]) => {
		$($k)* $vis struct $name ( $($s)* );
		$crate::__reflect! { @container [$name] {tuple [$($d)*]} {} {} {none} {none}; $($o)* }
	};

	// ---- Struct options. Slots: {fields} {rename_all} {deny_unknown_fields + default} {from} {into}. ----
	(@container $n:tt $f:tt {$($r:tt)*} {$($x:tt)*} $de:tt $ser:tt; rename_all = $v:literal, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f {$v} {$($x)*} $de $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt {$($x:tt)*} $de:tt $ser:tt; deny_unknown_fields, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r {$($x)* deny} $de $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt {$($x:tt)*} $de:tt $ser:tt; default, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r {$($x)* (default $crate::__private::default_of::<Self>)} $de $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt {$($x:tt)*} $de:tt $ser:tt; default = $p:path, $($rest:tt)*) => {
		$crate::__reflect! {
			@container $n $f $r {$($x)* (default |dst: *mut u8| unsafe { dst.cast::<Self>().write($p()) })} $de $ser; $($rest)*
		}
	};
	(@container $n:tt $f:tt $r:tt $x:tt $de:tt $ser:tt; from = $t:ty, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r $x {decode_from [$t]} $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt $x:tt $de:tt $ser:tt; try_from = $t:ty, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r $x {decode_try_from [$t]} $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt $x:tt $de:tt $ser:tt; into = $t:ty, $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r $x $de {[$t]}; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt $x:tt $de:tt $ser:tt; , $($rest:tt)*) => {
		$crate::__reflect! { @container $n $f $r $x $de $ser; $($rest)* }
	};
	(@container $n:tt $f:tt $r:tt $x:tt $de:tt $ser:tt; $k:ident $($rest:tt)*) => {
		::core::compile_error!(::core::concat!("unsupported struct option `reflect(", ::core::stringify!($k), ")`"));
	};
	(@container [$name:ident] $f:tt {$($r:tt)*} {$($x:tt)*} $de:tt $ser:tt;) => {
		const _: () = {
			// SAFETY: the table is built from this struct's own fields, types, and offsets.
			unsafe impl $crate::Reflect for $name {
				const SHAPE: &'static $crate::Shape = &$crate::Shape::new::<Self>(
					::core::stringify!($name),
					$crate::__reflect!(@convert $de $ser $crate::__reflect!(@struct_kind ($crate::__reflect!(@rule $($r)*)) {$($x)*} $f)),
				);
			}
		};
		const _: () = $crate::__private::check_struct(<$name as $crate::Reflect>::SHAPE);
	};

	(@rule) => { $crate::__private::Rule::None };
	(@rule $v:literal) => { $crate::__private::Rule::parse($v) };
	(@rule {$($v:tt)*}) => { $crate::__reflect!(@rule $($v)*) };

	(@convert {none} {none} $kind:expr) => { $kind };
	(@convert {$decode:ident [$de:ty]} {[$ser:ty]} $kind:expr) => {
		$crate::shape::Kind::Wrap(&$crate::shape::WrapDesc {
			ser: $crate::shape_of::<$ser>,
			de: $crate::shape_of::<$de>,
			encode: $crate::__private::encode_into::<Self, $ser>,
			decode: $crate::__private::$decode::<Self, $de>,
		})
	};
	(@convert $de:tt $ser:tt $kind:expr) => {
		::core::compile_error!("reflect(from) or reflect(try_from) needs reflect(into), and the reverse")
	};

	(@struct_kind $rule:tt {$($x:tt)*} {named [$(($i:tt, $f:ident, [$fty:ty], [$($fo:tt)*]))*]}) => {
		$crate::shape::Kind::Struct(&$crate::shape::StructDesc {
			fields: &[$(
				$crate::__reflect!(
					@field ($crate::__private::offset_of!(Self, $f)) [$fty]
					{$crate::__reflect!(@name $rule false $f)} {} {none} {::core::option::Option::None} {true} {true} {false} {$crate::shape_of::<$fty>};
					$($fo)*
				),
			)*],
			deny_unknown: $crate::__reflect!(@has deny $($x)*),
			default: $crate::__reflect!(@default_fn $($x)*),
		})
	};
	(@struct_kind $rule:tt $x:tt {unit}) => { $crate::shape::Kind::Unit };
	(@struct_kind $rule:tt $x:tt {tuple [($i:tt, $b:ident, [$fty:ty], [])]}) => {
		$crate::shape::Kind::Wrap(&$crate::shape::WrapDesc {
			ser: $crate::shape_of::<$fty>,
			de: $crate::shape_of::<$fty>,
			encode: |ptr: *const u8, f: &mut dyn FnMut(*const u8)| {
				// SAFETY: the codec passes this newtype.
				f(::core::ptr::from_ref(unsafe { &(*ptr.cast::<Self>()).$i }).cast())
			},
			decode: |dst: *mut u8, init: $crate::shape::Init<'_>| {
				let mut slot = ::core::mem::MaybeUninit::<$fty>::uninit();
				init(slot.as_mut_ptr().cast())?;
				// SAFETY: the init filled the slot, and the codec passes an uninitialized newtype.
				unsafe { dst.cast::<Self>().write(Self(slot.assume_init())) };
				Ok(())
			},
		})
	};
	(@struct_kind $rule:tt $x:tt {tuple [$(($i:tt, $b:ident, [$fty:ty], [$($fo:tt)*]))*]}) => {
		$crate::shape::Kind::Tuple(&[$(
			$crate::__reflect!(
				@field ($crate::__private::offset_of!(Self, $i)) [$fty]
				{""} {} {none} {::core::option::Option::None} {true} {true} {false} {$crate::shape_of::<$fty>};
				$($fo)*
			),
		)*])
	};

	(@has deny deny $($x:tt)*) => { true };
	(@has deny $other:tt $($x:tt)*) => { $crate::__reflect!(@has deny $($x)*) };
	(@has deny) => { false };
	(@default_fn) => { ::core::option::Option::None };
	(@default_fn (default $($d:tt)*) $($x:tt)*) => {
		::core::option::Option::Some::<unsafe fn(*mut u8)>($($d)*)
	};
	(@default_fn $other:tt $($x:tt)*) => { $crate::__reflect!(@default_fn $($x)*) };

	// ---- A field's options. Slots: {name} {aliases} {default} {skip_if} {ser} {de} {flatten} {shape}. ----
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; rename = $v:literal, $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t {$v} $a $d $si $s $de $fl $sh; $($rest)*)
	};
	(@field $o:tt $t:tt $n:tt {$($a:tt)*} $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; alias = $v:literal, $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t $n {$($a)* $v,} $d $si $s $de $fl $sh; $($rest)*)
	};
	(@field $o:tt [$fty:ty] $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; default, $($rest:tt)*) => {
		$crate::__reflect!(@field $o [$fty] $n $a {$crate::__private::default_of::<$fty>} $si $s $de $fl $sh; $($rest)*)
	};
	(@field $o:tt [$fty:ty] $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; default = $p:path, $($rest:tt)*) => {
		$crate::__reflect!(
			@field $o [$fty] $n $a {|dst: *mut u8| unsafe { dst.cast::<$fty>().write($p()) }} $si $s $de $fl $sh; $($rest)*
		)
	};
	(@field $o:tt [$fty:ty] $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; skip_serializing_if = $p:path, $($rest:tt)*) => {
		$crate::__reflect!(
			@field $o [$fty] $n $a $d {::core::option::Option::Some::<unsafe fn(*const u8) -> bool>(
				|ptr: *const u8| $p(unsafe { &*ptr.cast::<$fty>() })
			)} $s $de $fl $sh; $($rest)*
		)
	};
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; skip_serializing, $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t $n $a $d $si {false} $de $fl $sh; $($rest)*)
	};
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; skip_deserializing, $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t $n $a $d $si $s {false} $fl $sh; $($rest)*)
	};
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; skip, $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t $n $a $d $si {false} {false} $fl $sh; $($rest)*)
	};
	(@field $o:tt [$fty:ty] $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; flatten, $($rest:tt)*) => {
		$crate::__reflect!(@field $o [$fty] $n $a $d $si $s $de {true} $sh; $($rest)*)
	};
	(@field $o:tt [$fty:ty] $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; with = $w:ty, $($rest:tt)*) => {
		$crate::__reflect!(@field $o [$fty] $n $a $d $si $s $de $fl {$crate::__private::via::<$fty, $w>}; $($rest)*)
	};
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; , $($rest:tt)*) => {
		$crate::__reflect!(@field $o $t $n $a $d $si $s $de $fl $sh; $($rest)*)
	};
	(@field $o:tt $t:tt $n:tt $a:tt $d:tt $si:tt $s:tt $de:tt $fl:tt $sh:tt; $k:ident $($rest:tt)*) => {
		::core::compile_error!(::core::concat!("unsupported field option `reflect(", ::core::stringify!($k), ")`"))
	};
	(@field ($off:expr) [$fty:ty] {$($n:tt)*} {$($a:tt)*} {$($d:tt)*} {$($si:tt)*} {$($s:tt)*} {$($de:tt)*} {$($fl:tt)*} {$($sh:tt)*};) => {{
		$crate::__reflect!(@flatten_check {$($fl)*} [$fty]);
		$crate::shape::Field {
			name: $($n)*,
			aliases: &[$($a)*],
			offset: $off,
			shape: $($sh)*,
			default: $crate::__reflect!(@field_default [$fty] {$($d)*} {$($de)*}),
			skip_if: $($si)*,
			ser: $($s)*,
			de: $($de)*,
			flatten: $($fl)*,
		}
	}};

	(@flatten_check {false} [$fty:ty]) => {};
	(@flatten_check {true} [$fty:ty]) => {
		const _: () = ::core::assert!(
			$crate::__private::flattens::<$fty>(),
			"reflect(flatten) takes a struct, a map, or a tagged enum"
		);
	};
	(@field_default [$fty:ty] {none} {false}) => {
		$crate::shape::Default::Skipped($crate::__private::default_of::<$fty>)
	};
	(@field_default [$fty:ty] {none} {true}) => { $crate::shape::Default::None };
	(@field_default [$fty:ty] {$($d:tt)*} $de:tt) => { $crate::shape::Default::Field($($d)*) };

	// ---- A name, renamed by `rename_all` at compile time. ----
	(@name ($($rule:tt)*) $variant:literal $id:ident) => {{
		const SRC: &str = $crate::__private::unraw(::core::stringify!($id));
		const RULE: $crate::__private::Rule = $($rule)*;
		const LEN: usize = $crate::__private::renamed_len(RULE, $variant, SRC);
		const BUF: [u8; LEN] = $crate::__private::renamed::<LEN>(RULE, $variant, SRC);
		$crate::__private::utf8(&BUF)
	}};

	// ---- Enum variants. ----
	// State: callback, declaration tokens, specs `(index, kind, name, ...)`, current options,
	// current kept attributes, remaining variant indexes.
	(@variants $cb:tt [$($decl:tt)*] [$($v:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[reflect($($a:tt)*)] $($rest:tt)*) => {
		$crate::__reflect! { @variants $cb [$($decl)*] [$($v)*] [$($co)* $($a)* ,] [$($ck)*] $ix; $($rest)* }
	};
	(@variants $cb:tt [$($decl:tt)*] [$($v:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt; #[$($a:tt)*] $($rest:tt)*) => {
		$crate::__reflect! { @variants $cb [$($decl)*] [$($v)*] [$($co)*] [$($ck)* #[$($a)*]] $ix; $($rest)* }
	};
	(@variants $cb:tt $decl:tt $v:tt $co:tt $ck:tt [$i:tt $($ix:tt)*];
		$V:ident { $($body:tt)* } $(= $disc:expr)? $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@with_fields (@fields (@variant_struct $cb $decl $v $co $ck [$($ix)*] $i $V [$(= $disc)?] [$($($rest)*)?]) [] [] [] [])
			$($body)*
		}
	};
	(@variants $cb:tt $decl:tt $v:tt $co:tt $ck:tt [$i:tt $($ix:tt)*];
		$V:ident ( $($body:tt)* ) $(= $disc:expr)? $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@with_fields (@tfields (@variant_tuple $cb $decl $v $co $ck [$($ix)*] $i $V [$(= $disc)?] [$($($rest)*)?]) [] [] [] [])
			$($body)*
		}
	};
	(@variants $cb:tt [$($decl:tt)*] [$($v:tt)*] [$($co:tt)*] [$($ck:tt)*] [$i:tt $($ix:tt)*];
		$V:ident $(= $disc:expr)? $(, $($rest:tt)*)?) => {
		$crate::__reflect! {
			@variants $cb [$($decl)* $($ck)* $V $(= $disc)?,] [$($v)* ($i, unit, $V, [$($co)*])] [] [] [$($ix)*]; $($($rest)*)?
		}
	};
	(@variants ($($cb:tt)*) [$($decl:tt)*] [$($v:tt)*] [] [] $ix:tt;) => {
		$crate::__reflect! { $($cb)* [$($decl)*] [$($v)*] }
	};
	(@variant_struct $cb:tt [$($decl:tt)*] [$($v:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt $i:tt $V:ident [$($disc:tt)*] [$($rest:tt)*]
		[$($s:tt)*] [$($d:tt)*]) => {
		$crate::__reflect! {
			@variants $cb [$($decl)* $($ck)* $V { $($s)* } $($disc)*,] [$($v)* ($i, named, $V, [$($co)*], [$($d)*])] [] [] $ix; $($rest)*
		}
	};
	(@variant_tuple $cb:tt [$($decl:tt)*] [$($v:tt)*] [$($co:tt)*] [$($ck:tt)*] $ix:tt $i:tt $V:ident [$($disc:tt)*] [$($rest:tt)*]
		[$($s:tt)*] [$($d:tt)*]) => {
		$crate::__reflect! {
			@variants $cb [$($decl)* $($ck)* $V ( $($s)* ) $($disc)*,] [$($v)* ($i, tuple, $V, [$($co)*], [$($d)*])] [] [] $ix; $($rest)*
		}
	};

	// ---- Enums. ----
	(@enum [$($o:tt)*] [$($k:tt)*] [$vis:vis] $name:ident [$($decl:tt)*] [$($v:tt)*]) => {
		$($k)* $vis enum $name { $($decl)* }
		$crate::__reflect! { @enum_options [$name] [$($v)*] {} {$crate::shape::Tag::External} {none} {none}; $($o)* }
	};
	// Slots: {variants} {rename_all} {tag} {from} {into}.
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; rename_all = $x:literal, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v {$x} $t $de $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; tag = $x:literal, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r {$crate::shape::Tag::Internal($x)} $de $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; untagged, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r {$crate::shape::Tag::Untagged} $de $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; from = $x:ty, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r $t {decode_from [$x]} $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; try_from = $x:ty, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r $t {decode_try_from [$x]} $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; into = $x:ty, $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r $t $de {[$x]}; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; , $($rest:tt)*) => {
		$crate::__reflect! { @enum_options $n $v $r $t $de $ser; $($rest)* }
	};
	(@enum_options $n:tt $v:tt $r:tt $t:tt $de:tt $ser:tt; $k:ident $($rest:tt)*) => {
		::core::compile_error!(::core::concat!("unsupported enum option `reflect(", ::core::stringify!($k), ")`"));
	};
	(@enum_options [$name:ident] [$(($i:tt, $($spec:tt)*))*] $r:tt {$($t:tt)*} $de:tt $ser:tt;) => {
		const _: () = {
			// SAFETY: the table is built from this enum's own variants, field types, and patterns.
			unsafe impl $crate::Reflect for $name {
				const SHAPE: &'static $crate::Shape = &$crate::Shape::new::<Self>(
					::core::stringify!($name),
					$crate::__reflect!(@convert $de $ser $crate::shape::Kind::Enum(&$crate::shape::EnumDesc {
						tag: $($t)*,
						variants: &[$($crate::__reflect!(@variant ($crate::__reflect!(@rule $r)) $($spec)*),)*],
						index: |ptr: *const u8| {
							// SAFETY: the codec passes this enum; the patterns bind nothing.
							match unsafe { &*ptr.cast::<Self>() } {
								$($crate::__reflect!(@pattern $($spec)*) => $i,)*
							}
						},
					})),
				);
			}
		};
		const _: () = $crate::__private::check_enum(
			<$name as $crate::Reflect>::SHAPE,
			&[$($crate::__reflect!(@inline $($spec)*),)*],
		);
	};

	(@pattern unit, $V:ident, $o:tt) => { Self::$V };
	(@pattern named, $V:ident, $o:tt, $d:tt) => { Self::$V { .. } };
	(@pattern tuple, $V:ident, $o:tt, $d:tt) => { Self::$V(..) };

	(@inline tuple, $V:ident, $o:tt, [($i:tt, $b:ident, [$fty:ty], $fo:tt)]) => { $crate::__private::inlines::<$fty>() };
	(@inline $($spec:tt)*) => { true };

	// ---- A variant's options, then its table. Slots: {name} {aliases} {other} {rename_all}. ----
	(@variant $rule:tt $kind:ident, $V:ident, [$($o:tt)*] $(, $d:tt)?) => {
		$crate::__reflect!(@voptions $rule [$kind $V $($d)?] {$crate::__reflect!(@name $rule true $V)} {} {false} {}; $($o)*)
	};
	(@voptions $rule:tt $s:tt $n:tt $a:tt $ot:tt $r:tt; rename = $v:literal, $($rest:tt)*) => {
		$crate::__reflect!(@voptions $rule $s {$v} $a $ot $r; $($rest)*)
	};
	(@voptions $rule:tt $s:tt $n:tt {$($a:tt)*} $ot:tt $r:tt; alias = $v:literal, $($rest:tt)*) => {
		$crate::__reflect!(@voptions $rule $s $n {$($a)* $v,} $ot $r; $($rest)*)
	};
	(@voptions $rule:tt $s:tt $n:tt $a:tt $ot:tt $r:tt; other, $($rest:tt)*) => {
		$crate::__reflect!(@voptions $rule $s $n $a {true} $r; $($rest)*)
	};
	(@voptions $rule:tt $s:tt $n:tt $a:tt $ot:tt $r:tt; rename_all = $v:literal, $($rest:tt)*) => {
		$crate::__reflect!(@voptions $rule $s $n $a $ot {$v}; $($rest)*)
	};
	(@voptions $rule:tt $s:tt $n:tt $a:tt $ot:tt $r:tt; , $($rest:tt)*) => {
		$crate::__reflect!(@voptions $rule $s $n $a $ot $r; $($rest)*)
	};
	(@voptions $rule:tt $s:tt $n:tt $a:tt $ot:tt $r:tt; $k:ident $($rest:tt)*) => {
		::core::compile_error!(::core::concat!("unsupported variant option `reflect(", ::core::stringify!($k), ")`"))
	};
	(@voptions $rule:tt [unit $V:ident] {$($n:tt)*} {$($a:tt)*} {$($ot:tt)*} $r:tt;) => {
		$crate::shape::Variant {
			name: $($n)*,
			aliases: &[$($a)*],
			other: $($ot)*,
			kind: $crate::shape::VariantKind::Unit,
			fields: $crate::shape::StructDesc { fields: &[], deny_unknown: false, default: ::core::option::Option::None },
			project: |_: *const u8, _: &mut dyn FnMut(*const u8)| {},
			build: |dst: *mut u8, _: $crate::shape::Init<'_>| {
				// SAFETY: the codec passes an uninitialized enum.
				unsafe { dst.cast::<Self>().write(Self::$V) };
				Ok(())
			},
		}
	};
	(@voptions $rule:tt [named $V:ident [$(($i:tt, $f:ident, [$fty:ty], [$($fo:tt)*]))*]] {$($n:tt)*} {$($a:tt)*} {$($ot:tt)*} $r:tt;) => {
		$crate::shape::Variant {
			name: $($n)*,
			aliases: &[$($a)*],
			other: $($ot)*,
			kind: $crate::shape::VariantKind::Struct,
			fields: $crate::shape::StructDesc {
				fields: $crate::__reflect!(@vfields [($($fty,)*)] $r [$(($i, $f, [$fty], [$($fo)*]))*]),
				deny_unknown: false,
				default: ::core::option::Option::None,
			},
			project: |ptr: *const u8, f: &mut dyn FnMut(*const u8)| {
				// SAFETY: the codec passes this enum holding this variant.
				#[allow(unreachable_patterns, reason = "a one-variant enum's match has no other arm")]
				match unsafe { &*ptr.cast::<Self>() } {
					Self::$V { $($f),* } => { $(f(::core::ptr::from_ref($f).cast());)* }
					_ => ::core::unreachable!(),
				}
			},
			build: |dst: *mut u8, init: $crate::shape::Init<'_>| {
				let mut slot = ::core::mem::MaybeUninit::<($($fty,)*)>::uninit();
				init(slot.as_mut_ptr().cast())?;
				// SAFETY: the init filled the field tuple, and the codec passes an uninitialized enum.
				unsafe {
					let ($($f,)*) = slot.assume_init();
					dst.cast::<Self>().write(Self::$V { $($f),* });
				}
				Ok(())
			},
		}
	};
	(@voptions $rule:tt [tuple $V:ident [$(($i:tt, $b:ident, [$fty:ty], [$($fo:tt)*]))*]] {$($n:tt)*} {$($a:tt)*} {$($ot:tt)*} $r:tt;) => {
		$crate::shape::Variant {
			name: $($n)*,
			aliases: &[$($a)*],
			other: $($ot)*,
			kind: $crate::__reflect!(@tuple_kind $($b)*),
			fields: $crate::shape::StructDesc {
				fields: $crate::__reflect!(@vfields [($($fty,)*)] [$(($i, $b, [$fty], [$($fo)*]))*]),
				deny_unknown: false,
				default: ::core::option::Option::None,
			},
			project: |ptr: *const u8, f: &mut dyn FnMut(*const u8)| {
				// SAFETY: the codec passes this enum holding this variant.
				#[allow(unreachable_patterns, reason = "a one-variant enum's match has no other arm")]
				match unsafe { &*ptr.cast::<Self>() } {
					Self::$V($($b),*) => { $(f(::core::ptr::from_ref($b).cast());)* }
					_ => ::core::unreachable!(),
				}
			},
			build: |dst: *mut u8, init: $crate::shape::Init<'_>| {
				let mut slot = ::core::mem::MaybeUninit::<($($fty,)*)>::uninit();
				init(slot.as_mut_ptr().cast())?;
				// SAFETY: the init filled the field tuple, and the codec passes an uninitialized enum.
				unsafe {
					let ($($b,)*) = slot.assume_init();
					dst.cast::<Self>().write(Self::$V($($b),*));
				}
				Ok(())
			},
		}
	};
	// A variant's fields, at offsets into the tuple of their types, named or positional.
	(@vfields [$tuple:ty] $r:tt [$(($i:tt, $f:ident, [$fty:ty], [$($fo:tt)*]))*]) => {
		&[$(
			$crate::__reflect!(
				@field ($crate::__private::offset_of!($tuple, $i)) [$fty]
				{$crate::__reflect!(@name ($crate::__reflect!(@rule $r)) false $f)}
				{} {none} {::core::option::Option::None} {true} {true} {false} {$crate::shape_of::<$fty>};
				$($fo)*
			),
		)*]
	};
	(@vfields [$tuple:ty] [$(($i:tt, $b:ident, [$fty:ty], [$($fo:tt)*]))*]) => {
		&[$(
			$crate::__reflect!(
				@field ($crate::__private::offset_of!($tuple, $i)) [$fty]
				{""} {} {none} {::core::option::Option::None} {true} {true} {false} {$crate::shape_of::<$fty>};
				$($fo)*
			),
		)*]
	};
	(@tuple_kind $b:ident) => { $crate::shape::VariantKind::Newtype };
	(@tuple_kind $($b:ident)*) => { $crate::shape::VariantKind::Tuple };
}
