use super::*;

#[test]
fn bodies_values_and_hidden_members_go() {
	let source = r###"
import api.Mark as _Mark
/** Docs. */
class Counter internal constructor(internal val raw: Long, val size: Int) : Base() {
	init {
		kotlin.require(size > 0) { "${size} is not { positive" }
	}

	constructor(size: Int) : this(0L, size.let { it })

	fun mark(at: _Mark = _Mark.ZERO): String = "${at}}"

	override fun equals(other: Any?): Boolean =
		other is Counter && raw == other.raw

	internal fun hidden() {}
	@PublishedApi internal val also: Int get() = 1
	val held: Any? get() = raw

	companion object {
		val ZERO = Counter(1)
		private const val MAX = 2
	}
}
fun interface Waker { fun wake() }
typealias Handler = (Int) -> Unit
"###;
	assert_eq!(
		outline(source).unwrap(),
		r###"class Counter internal constructor(internal val raw: Long, val size: Int) : Base() {
	constructor(size: Int)
	fun mark(at: api.Mark = api.Mark.ZERO): String
	override fun equals(other: Any?): Boolean
	val held: Any?
	companion object {
		val ZERO = Counter(1)
	}
}
fun interface Waker {
	fun wake()
}
typealias Handler = (Int) -> Unit
"###
	);
}

#[test]
fn multiline_header_and_enum() {
	let source = r###"
data class Parcel(
	val mark: Int,
	val payload: String,
) {
	fun total(): Long {
		return 1
	}
}
enum class Bound {
	UNBOUNDED,
	INCLUDED,
}
"###;
	assert_eq!(
		outline(source).unwrap(),
		r###"data class Parcel(val mark: Int, val payload: String) {
	fun total(): Long
}
enum class Bound {
	UNBOUNDED,
	INCLUDED,
}
"###
	);
}

#[test]
fn malformed() {
	assert!(outline("fun f() = \"open\n").is_err());
}
