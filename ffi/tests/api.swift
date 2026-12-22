// The api fixture's Swift test: the script fixtures/api/examples/transcript.rs runs
// natively, through the generated Swift, which tests/fixtures/transcript writes as
// transcript.swift's `transcript()`. tests/fixtures.rs compares the transcripts. Each
// function transcript.rs defines is this file's, by the same name.
//
// With an argument, it instead checks what only Swift says, the futures' semantics, what
// releasing frees, or breaks a contract, which must fail.

import Api
import BasicContainers
import Foundation
#if os(Linux)
import NoDump
#endif

// The Log callback: keeps even levels.
final class Print: Log {
	func log(_ level: UInt8, _ line: String) -> Bool {
		print("log \(level) \(line)")
		return level % 2 == 0
	}

	// Swift frees it once Rust drops the implementation.
	deinit {
		print("freed")
	}
}

// The Undo callback: each method returns its own digit.
final class Edits: Undo {
	func delete(_ n: UInt32) -> UInt32 { n - 1 }
	func free() -> UInt32 { 2 }
	func type() -> UInt8 { 3 }
}

/// A Log that counts its frees.
final class DropLog: Log {
	let drops: Cell<Int>

	init(_ drops: Cell<Int>) {
		self.drops = drops
	}

	func log(_: UInt8, _: String) -> Bool {
		true
	}

	deinit {
		drops.value += 1
	}
}

/// A Log that cancels a task at each line, and counts them.
final class CancelLog: Log, @unchecked Sendable {
	let task: Cell<Task<Void, Swift.Error>?>
	let lines = Cell(0)

	init(_ task: Cell<Task<Void, Swift.Error>?>) {
		self.task = task
	}

	func log(_: UInt8, _: String) -> Bool {
		task.value?.cancel()
		lines.value += 1
		return true
	}
}

func text(_ data: Bytes) -> String {
	String(decoding: data, as: UTF8.self)
}

/// `text`'s UTF-8, lent to `body` as a span.
func lend<R: ~Copyable>(_ text: String, _ body: (Swift.Span<UInt8>) throws -> R) rethrows -> R {
	try Bytes(text.utf8).withSpan(body)
}

/// The refusal `refuse` throws for `reason`: a class, since Swift throws it.
func refusal(_ reason: String) -> Refusal {
	do {
		_ = try refuse(reason)
	} catch CallError<Refusal>.err(let refusal) {
		return refusal
	} catch {}
	fatalError("refuse returned")
}

/// A refusal whose handle a move into `reasons` closed.
func closedRefusal() -> Refusal {
	let kept = refusal("z")
	var moved = UniqueArray<Tuple2<Counter, Refusal>>()
	moved.append(Tuple2(try! Counter.new("c", 3), kept))
	_ = try! reasons(moved, nil)
	return kept
}

/// A path's bytes as Rust's `escape_ascii` prints them.
func escaped(_ path: PathBuf) -> String {
	var out = ""
	for b in path.bytes {
		switch b {
		case 0x09: out += "\\t"
		case 0x0d: out += "\\r"
		case 0x0a: out += "\\n"
		case 0x5c, 0x27, 0x22: out += "\\" + String(UnicodeScalar(b))
		case 0x20..<0x7f: out += String(UnicodeScalar(b))
		default: out += "\\x" + String(b, radix: 16).leftPadded(2)
		}
	}
	return out
}

extension String {
	func leftPadded(_ width: Int) -> String {
		String(repeating: "0", count: max(0, width - count)) + self
	}
}

func check(_ ok: Bool, _ what: String) {
	if !ok {
		FileHandle.standardError.write(Data("failed: \(what)\n".utf8))
		exit(1)
	}
}

/// A value a task sets and the test reads, under a lock.
final class Cell<T>: @unchecked Sendable {
	private let lock = NSLock()
	private var stored: T

	init(_ value: T) {
		stored = value
	}

	var value: T {
		get {
			lock.lock()
			defer { lock.unlock() }
			return stored
		}
		set {
			lock.lock()
			defer { lock.unlock() }
			stored = newValue
		}
	}
}

/// A queue of jobs that a test runs when it chooses: the executor its tasks prefer, so a
/// call resumes on it.
/// A value that is not Send, which a test hands another thread to misuse.
final class Held: @unchecked Sendable {
	let local: Local

	init(_ local: consuming Local) {
		self.local = local
	}
}

final class Queue: TaskExecutor, @unchecked Sendable {
	private let lock = NSLock()
	private var jobs: [UnownedJob] = []

	func enqueue(_ job: UnownedJob) {
		lock.lock()
		defer { lock.unlock() }
		jobs.append(job)
	}

	var size: Int {
		lock.lock()
		defer { lock.unlock() }
		return jobs.count
	}

	func drain() {
		while true {
			lock.lock()
			let job = jobs.isEmpty ? nil : jobs.removeFirst()
			lock.unlock()
			guard let job else { return }
			job.runSynchronously(on: asUnownedTaskExecutor())
		}
	}

	/// Run `body` as a task that prefers this queue.
	@discardableResult
	func launch(_ body: @escaping @Sendable () async throws -> Void) -> Task<Void, Swift.Error> {
		Task(executorPreference: self, operation: body)
	}
}

/// An actor awaiting an eager future, whose closure Rust calls before the call returns.
actor Probe {
	func count(_ n: UInt32) async throws -> UInt32 {
		try await counted(n) { _ in self.preconditionIsolated("a future runs on its caller's actor") }
	}
}

/// `body`'s result, waiting on this thread for it to finish on the global executor.
func block<T: Sendable>(_ body: @escaping @Sendable () async throws -> T) -> T {
	let done = DispatchSemaphore(value: 0)
	let result = Cell<Result<T, Swift.Error>?>(nil)
	Task {
		do {
			result.value = .success(try await body())
		} catch {
			result.value = .failure(error)
		}
		done.signal()
	}
	done.wait()
	// Moved out, since the task may release its hold on `result` only after this returns.
	let value = result.value!
	result.value = nil
	return try! value.get()
}

/// A channel's futures, on an executor the script drains, so it sees each wait and the
/// wake that queues its resume.
func channel() {
	let channel = Channel.new()
	let wakes = Cell(0)
	let q = Queue()
	let got = Cell<Bytes?>(nil)
	q.launch { got.value = try await channel.recv() }
	q.drain()
	print("recv pending \(got.value == nil)")
	try! channel.send(Bytes("hi".utf8))
	wakes.value += q.size
	print("woken \(wakes.value)")
	q.drain()
	print("recv \(text(got.value!))")
	block {
		try! channel.send(Bytes())
		do {
			print("nonempty \(try await channel.recvNonempty().count)")
		} catch {
			print("nonempty err \(error)")
		}
		var four = Batch.new(), two = Api.pair()
		let filled = try await fill4(&four, 9) + fill2(&two, 1)
		print("fill \(filled.map { Swift.String($0) }.joined(separator: " "))")
		// The send happens at the call, before the future is first polled.
		try await channel.sendLater(Bytes("eager".utf8))
		print("recv \(text(try await channel.recv()))")
		// The send happens at the call, and the future borrows the channel and the tag.
		print("tagged \(try await channel.tagged("tag".asRef()))")
		let items: ArraySlice<UInt32> = [1, 2, 3]
		print("itemized \(try await channel.itemized(items.span))")
		let abc = Bytes("abc".utf8).asRef()
		print("byte_len \(try await byteLen(abc))")
		try! channel.send(Bytes("sized".utf8))
		let (payload, size) = try await channel.recvSized()
		print("sized \(text(payload)) \(size)")
	}
	// The waker moves into Rust, which keeps it until the send wakes it.
	try! channel.notify { wakes.value += 1 }
	try! channel.send(Bytes("rung".utf8))
	print("woken \(wakes.value)")
	block {
		// A poll with no async twin is a future.
		print("take \(text(try await channel.pollTake()))")
		// A `&mut self` poll needs a binding of its own, which a closure cannot capture.
		var measured = Channel.new()
		try! measured.send(Bytes("measured".utf8))
		print("measure \(try await measured.pollMeasure(2))")
	}
	// A context is made of the waker, which Rust keeps until the send wakes it.
	try! channel.listen { wakes.value += 1 }
	try! channel.send(Bytes("heard".utf8))
	print("woken \(wakes.value)")
	// A returned waker wakes the waiter's task through Rust until released.
	do {
		let waiter = Waiter.new { wakes.value += 1 }
		try! waiter.waker()()
		try! waiter.context()()
	}
	print("woken \(wakes.value)")
}

/// A kept closure: called again at the instant it asks for, then once its waiter wakes.
func drive() {
	let start = Moment.new(0, 1000)!
	let calls = Cell(0)
	let stopped = block {
		try await Api.drive(start) { now, waiter in
			calls.value += 1
			switch calls.value {
			case 1: return now.after(5)
			case 2:
				print("drive \(now.millis() - start.millis())")
				try! waiter.waker()()
				return nil
			default: throw StringError(error: "stopped after \(calls.value)")
			}
		}
	}
	print("drive \(stopped)")
}

/// Readers over bytes, whose reads fail, and that seek past `Int64.max`.
func readers() {
	var memory = Memory(Data("hello world".utf8))
	printTail { try tail(&memory, 5) }
	check(memory.at == 6, "a reader's seeks stay once the call returns")
	var broken = Broken()
	printTail { try tail(&broken, 5) }
	// A seek from the start reaches the reader whole, past `Int64.max`, as `Cursor` takes one.
	var far = Far()
	do {
		print("sought \(try seekTo(&far, UInt64.max))")
	} catch {
		print("sought error \(error)")
	}
}

/// The transcript's streams, each iterated as an `AsyncSequence`: to its end, left early,
/// and to an error, past which the stream goes on.
func streams() {
	block {
		var counts: [Swift.String] = []
		for try await count in Countdown.new(3).stream() {
			counts.append(Swift.String(count))
		}
		print("countdown \(counts.joined(separator: " "))")
		// A loop left early takes nothing past the item it stopped at.
		let countdown = Countdown.new(5).stream()
		for try await count in countdown {
			if count == 4 {
				break
			}
		}
		print("countdown after break \(try await countdown.next()!)")
		// Each payload sends the next, which `!` fails and an empty one ends.
		let channel = Channel.new()
		let feed = try channel.feed().stream()
		for first in ["a", "c"] {
			try channel.send(Bytes(first.utf8))
			do {
				for try await payload in feed {
					print("feed \(text(payload))")
					let reply = switch text(payload) {
					case "a": "b"
					case "b": "!"
					default: ""
					}
					try channel.send(Bytes(reply.utf8))
				}
				print("feed end")
			} catch {
				print("feed error \(error)")
			}
		}
	}
}

/// Futures of a value that is not Send, made on this thread, so awaited on an executor the
/// script drains on it.
func localLater(_ local: consuming Local) {
	let held = Held(local)
	let later = Cell<UInt32>(0)
	let q = Queue()
	q.launch { later.value = try await localOrNewLater(local: held.local).bump() }
	q.drain()
	print("local later \(later.value)")
	print("local later fresh \(block { try await localOrNewLater().bump() })")
}

/// A path no Rust string spells: bytes that are not UTF-8.
func unspelled() -> PathBuf {
	PathBuf(bytes: Bytes([0xff]))
}

/// A path's bytes in hex.
func pathHex(_ path: PathBuf) -> String {
	hex(path.bytes)
}

/// A duration as its seconds and nine digits of nanoseconds.
func seconds(_ d: RustDuration) -> String {
	"\(d.secs).\(String(d.nanos).leftPadded(9))"
}

/// A duration in whole milliseconds.
func millis(_ d: RustDuration) -> UInt64 {
	d.secs * 1000 + UInt64(d.nanos) / 1_000_000
}

/// A char's code point.
func code(_ c: Unicode.Scalar) -> UInt32 {
	c.value
}

/// The list reversed.
func reversed<T: ~Copyable>(_ list: consuming UniqueArray<T>) -> UniqueArray<T> {
	var out = UniqueArray<T>()
	while list.count > 0 {
		out.append(list.remove(at: list.count - 1))
	}
	return out
}

/// Each float's bits.
func f64Bits(_ floats: [Double]) -> [UInt64] {
	floats.map(\.bitPattern)
}

/// An eraser whose methods differ only by a trailing underscore, which Swift keeps apart by
/// their labels.
struct Eraser: ClashEraser {
	func delete(_ new2: UInt8, _ new: UInt8) -> UInt8 { new2 * 10 + new }
	func delete() -> UInt8 { 3 }
}

/// A count named with a trailing underscore in Rust, whose C names join no `__`.
struct Count: ClashCount {
	func next() -> UInt32 { 4 }
}

/// What the transcript's script says only in Rust, or Swift alone has: its own types'
/// conversions, the errors and checks it throws, and its protocols.
func checks() {
	do {
		var shelf = try Shelf.new("fiction")
		try shelf.add(Book.new("one", 1))
		var book: RefMut<Book> = try shelf.bookMut(0)
		let other = try Book.new("two", 2)
		try book.retitle(other.title())
		let shared: Ref<Book> = try shelf.book(0)
		check(try shared.same(other), "a mutable borrow updates the original")
		let (first, second, pages) = try catalog(shared, other, false)
		check(try first.pages() == pages && second!.pages() == 2, "tuple loans keep their lenders")
		// Untyped, as Swift 6.3 crashes on it typed (`swift_catch_crash.swift`).
		do throws(any Swift.Error) {
			_ = try catalog(shared, other, true)
			fatalError("catalog succeeded")
		} catch CallError<BorrowError<Ref<Book>>>.err(let error) {
			check(try error.value.pages() == 2, "the error borrows the second book")
		}
		let words = "one two".asRef()
		defer { withExtendedLifetime(words) {} }
		check(try firstWord(firstWord(words)).clone() == "one", "a returned string lends again")

		var scratch = try Scratch.new("ab cd")
		let bytes: RefMut<RustSliceU8> = try scratch.bytesMut()
		check(try head(bytes.shared, 2).clone() == Bytes([97, 98]), "a mutable byte loan lends a shared one")
		let text: RefMut<RustStr> = try scratch.textMut()
		check(try firstWord(text.shared).clone() == "ab", "a mutable text loan lends a shared one")
		do {
			_ = try bytes.shared.clone()
			fatalError("a mutable byte loan outlived another")
		} catch {}
		let (someBytes, someText) = try scratch.partsMut()
		check(
			try someBytes!.shared.clone() == Bytes([97, 98, 32, 99, 100]) && someText!.shared.clone() == "ab cd",
			"mutable byte and text loans of one call live together")
		var blank = try Scratch.new("")
		let (noBytes, noText) = try blank.partsMut()
		check(noBytes == nil && noText == nil, "an absent mutable loan is nil")
	} catch {
		fatalError("\(error)")
	}

	var source: [Swift.UInt8] = [1, 2]
	let snapshot = StaticBytes(source)
	source[0] = 9
	let der = Der.fromSlice(snapshot)
	check(try! der.bytes().first == 1, "StaticBytes snapshots its input")

	let chair = try! seat(Mark.of(7), 2)
	check(try! (chair.count() == 7 && chair.count() == 7 && chair.mark.count() == 7), "shared receivers keep nested handles")
	var score = Score.of(5)
	_ = try! chair.intoRef()
	check(refused("Score.note") { _ = try score.note(chair.mark) } && score.count() == 5, "a failed check leaves the receiver intact")
	check(block { try await Clash.int(3).tagged("tag".asRef()) } == "tag Int(3)", "an async value receiver lives through await")

	check(WORD == UInt.max, "a 64-bit host has WORD")
	check(U128(high: .max, low: .max).description == "340282366920938463463374607431768211455", "a u128's decimal digits")
	check(ArrayU8x4([1, 2, 3]) == nil, "3 bytes are no [u8; 4]")
	check(ArrayU8x4([1, 2, 3, 4])! == ArrayU8x4([1, 2, 3, 4])!, "arrays of the same bytes are equal")
	check(ArrayU8x4([1, 2, 3, 4])! != ArrayU8x4([1, 2, 3, 5])!, "arrays differ by their last byte")
	check(sumLists([], nil, []) == 0 && sumLists([1, 2], nil, [4]) == 7, "lists of no numbers and of some cross")
	check(advance(.init_(1)) == .init_(0) && advance(.init_(0)) == .done, "a variant named init crosses")
	check(ClashLevel.default() == .default_ && ClashLevel.debug.index() == 2, "a variant named as Default's member crosses")
	// Names that differ only by trailing underscores, each reaching its own Rust: a name Swift
	// spells as Rust does keeps it, whichever comes first.
	let underscored = ClashUnderscored(new_: 1, new: 2, debug: 3, default: 4)
	check(clashUnderscored(underscored, .delete, .set(new_: 5, new: 6)) == 2_561_234, "names apart by trailing underscores cross")
	let next = clashUnderscoredNext(underscored, .set(new_: 5, new: 6))
	check(
		next.0 == ClashUnderscored(new_: 2, new: 3, debug: 4, default: 5) && next.1 == ClashChange.set(new_: 6, new: 5),
		"names apart by trailing underscores cross back"
	)
	check(ClashOp.delete_ != ClashOp.delete, "values apart by a trailing underscore")
	check(clashErased(Eraser()) == 123, "a protocol's methods apart by a trailing underscore")
	check(ClashEscaped(new: 3).delete() == 3 && ClashEscaped(new: 3).delete(1, 2) == 213, "methods apart by a trailing underscore")
	check(clashErase_() == 2 && clashErase() == 1, "functions apart by a trailing underscore")
	// Items whose Rust names end in `_`, so every C name joined to them keeps one `_`.
	let notch = ClashNotch.new(3)
	check(try! (notch.count() == 3 && notch.clone() == notch && ClashNotch.default() < notch), "a class named with a trailing underscore")
	check(try! (notch.description == "notch 3" && notch.debugDescription == "Notch_ { count: 3 }"), "a class named with a trailing underscore prints")
	check(clashNotches(2).count == 2, "a list of a class named with a trailing underscore")
	check(clashShifted(1, .up(2)) == 3 && clashShifted(1, .down) == 0, "an enum named with a trailing underscore")
	check(clashShifted(5, .tag(2)) == 3, "a variant named as the tag")
	check(ClashShift.up(2).debugDescription == "Up(2)", "an enum named with a trailing underscore prints")
	check(clashCounted(Count()) == 5, "a protocol named with a trailing underscore")
	// Fields named as `Display`'s and `Debug`'s members, which take a trailing `_`.
	let described = ClashDescribed(description_: 1, debugDescription_: 2)
	check(clashDescribed(described) == 12 && described.description == "12", "fields named as a trait's members")
	// A static function and a method named alike.
	check(try! (ClashStore.count() == 7 && ClashStore.new(5).count() == 5), "a static function and a method named alike")
	check(try! ClashStore.open().open() == 7, "a static constructor and a method named alike")
	// Rust's `lend()` keeps its name beside the overload of `lend_` that leaves out `store`.
	let lent = ClashStore.new(3)
	check(try! (clashLend() == 9 && clashLend_() == 0 && clashLend_(store: lent) == 4), "an overload apart from a function by a trailing underscore")

	// Rust's seconds are a u64, past Int64's.
	let rustMax = try! RustDuration(secs: .max, nanos: 999_999_999)
	let past = RustDuration.seconds(UInt64(Int64.max) + 1)
	check(
		extended(past, try! RustDuration(secs: UInt64(Int64.max), nanos: 999_999_999)) == rustMax,
		"a duration past Int64's seconds crosses")
	check(extended(try! RustDuration(secs: .max, nanos: 999_999_996), .nanoseconds(3)) == rustMax, "Rust's longest duration crosses")
	check(extended(rustMax, .nanoseconds(1)) == nil, "Rust refuses a duration past its longest")
	durations(rustMax)
	do {
		let two = try! Counter.new("two", 2)
		let three = try! Counter.new("three", 3)
		// A list and an option holding a struct beside a class, whose handle each moves.
		var pairs = UniqueArray<Tuple2<Counter, Refusal>>()
		pairs.append(Tuple2(try! Counter.new("a", 1), refusal("x")))
		check(
			try! reasons(pairs, Tuple2(Counter.new("b", 2), refusal("y")))
				== "a refused: x, b refused: y",
			"reasons moves a struct and a class out of a list and an option"
		)
		// Tuples C names alike, as a list and an array do, keep their own Swift types.
		let fixed = try! Counter.new("h", (7 << 32) | 5).halves()
		let listed = try! Counter.new("l", (7 << 32) | 5).halvesListed()
		check(fixed._1.items == [5, 7] && listed._1 == [5, 7], "a list and an array beside a class cross apart")
		check(try! fixed._0.get() == listed._0.get(), "each tuple keeps its class")
		// As are a map Swift holds as a `Dictionary` and one it holds as pairs.
		let sorted = try! namesSorted(Tuple2(Counter.new("m", 1), [2: "b", 1: "a"]))
		check(sorted._1.map(\.0) == [1, 2] && sorted._1.map(\.1) == ["a", "b"], "a Dictionary beside a class crosses sorted")
		if let entries = try! namesListed(Tuple2(Counter.new("n", 4), [(3, "c")])) {
			check(entries._1.map(\.0) == [3] && entries._1.map(\.1) == ["c"], "pairs beside a class cross in an Option")
			check(try! entries._0.get() == 4, "the Option's tuple keeps its class")
		} else {
			check(false, "namesListed returned nil for a tuple")
		}
		// Tuples of objects nest, each its arity's generic struct.
		let regrouped = try! regroup(Tuple2(Counter.new("o", 8), Tuple2(Counter.new("i", 9), 3)))
		check(regrouped._0 == 3 && regrouped._1._0 == 3, "a nested tuple's count crosses")
		check(try! regrouped._1._1.get() == 9 && regrouped._2.get() == 8, "each nested tuple keeps its class")
		// A class a move closed throws for each later call nesting it, and a protocol's
		// member, which cannot throw, traps (the "witness" case).
		let kept = closedRefusal()
		var again = UniqueArray<Tuple2<Counter, Refusal>>()
		again.append(Tuple2(try! Counter.new("d", 4), kept))
		do {
			_ = try reasons(again, nil)
			check(false, "reasons of a closed Refusal throws")
		} catch let e {
			check(e.function == "reasons" && e.message == "Refusal is closed", "reasons threw \(e)")
		}
		// A call that throws before Rust runs changes none of its arguments: it closes no
		// class it would move, and writes back no value Rust would.
		let live = refusal("live")
		var mixed = UniqueArray<Tuple2<Counter, Refusal>>()
		mixed.append(Tuple2(try! Counter.new("e", 5), live))
		mixed.append(Tuple2(try! Counter.new("f", 6), kept))
		check((try? reasons(mixed, nil)) == nil, "reasons of a closed Refusal beside a live one throws")
		check(live.description == "refused: live", "a refused call leaves the class it would move open")
		// Nor does it keep a callback it gave before the throw.
		let drops = Cell(0)
		check((try? relay(DropLog(drops), [kept])) == nil, "api_relay of a closed Refusal throws")
		check(drops.value == 1, "a call refused before Rust runs frees the callback it lowered")
		// Nor the buffers it gave Rust before the throw, alone or beside the closed class.
		check(try! excuse(tokenBytes(1, 1025), (tokenBytes(2, 1025), refusal("x"))) == 2051, "api_excuse sums its lengths")
		let given = dropped()
		do {
			let note = tokenBytes(1, 1025)
			let nested = tokenBytes(2, 1025)
			check((try? excuse(note, (nested, kept))) == nil, "api_excuse of a closed Refusal throws")
		}
		check(dropped() == given + 2, "a call refused before Rust runs frees the buffers it gave")
		var at = Point(x: 1, y: 2).asMut()
		check((try? nudgeBy(&at, kept)) == nil, "api_nudge_by of a closed Refusal throws")
		check(try! at.shared.clone() == Point(x: 1, y: 2), "a refused call writes nothing back")
		try! nudgeBy(&at, live)
		check(try! at.shared.clone() == Point(x: 5, y: 6), "a call writes back what Rust left")
		// Each optional borrowed parameter is an overload with and without its label.
		let one = try! Counter.new("one", 1)
		check(
			try! two.clamped() == 2 && two.clamped(low: three) == 3 && two.clamped(high: one) == 1
				&& two.clamped(low: one, high: three) == 2,
			"clamped overloads each optional borrow"
		)
	}
	do {
		// A draft borrows its ledger exclusively until it is consumed: the ledger refuses any
		// other use meanwhile.
		var ledger = Ledger.new()
		let draft = try! ledger.edit()
		do {
			_ = try ledger.published()
			check(false, "a lent ledger refuses a read")
		} catch let e {
			check(
				e.function == "Ledger.published"
					&& e.message == "a handle is borrowed exclusively by the value Ledger.edit returned",

				"a lent ledger threw \(e)"
			)
		}
		_ = consume draft
	}
	// A kept closure, called on another thread after the call that took it returned.
	check(try! Spawned.new { 7 }.join() == 7, "a kept closure runs on another thread")
	// A zero, which Swift's integer holds and Rust's `NonZero` does not, makes none, and a
	// record holding one keeps the protocols its traits give.
	check(refused("NonZero(_:)") { _ = try NonZero<UInt64>(0) }, "a zero makes no NonZero")
	check(Set([try! NonZero<Int8>(-1), try! NonZero(-1), try! NonZero(.min)]).count == 2, "a set of NonZero")
	check(try! NonZero<Int8>(.min) < NonZero(1), "a NonZero compares as its integer")
	let debuggable: any CustomDebugStringConvertible = nonZeros()
	check(debuggable.debugDescription == describeNonZeros(nonZeros()), "a record of NonZero is Debug")
	// The widest zero, and an array of the wrong length, make none either, so no call checks.
	check(refused("NonZero(_:)") { _ = try NonZero<U128>(0) }, "a zero makes no NonZero<U128>")
	check(refused("NonZero(_:)") { _ = try NonZero<I128>(0) }, "a zero makes no NonZero<I128>")
	check(refused("FixedArray3(_:)") { _ = try FixedArray3<UInt16>([1, 2]) }, "two items make no [u16; 3]")
	check(I128(high: .min, low: 0).description == "-170141183460469231731687303715884105728", "the least I128's digits")
	// A shared `Arc` lends its value only shared, and an owned handle's value moves into the
	// `Arc` a call takes, spending the handle.
	var shared = sharedPinboard()
	check(refused("Pinboard.clear") { try shared.clear() }, "a shared Arc refuses &mut")
	let own = Pinboard.new()
	check(!(try! isSharedPinboard(own, "d")), "an owned handle moves into its own Arc")
	check(refused("Pinboard.posts") { _ = try own.posts() }, "an owned handle an Arc took is spent")
	lossless()
	print("checks ok")
}

/// Print each of `n`'s lists, its floats as their bits, as transcript.rs does.
func numbers(_ what: String, _ n: Numbers) {
	print("\(what) u16 \(n.u16s)")
	print("\(what) u32 \(n.u32s)")
	print("\(what) u64 \(n.u64s)")
	print("\(what) i8 \(n.i8s)")
	print("\(what) i16 \(n.i16s)")
	print("\(what) i32 \(n.i32s)")
	print("\(what) i64 \(n.i64s)")
	print("\(what) f32 \(n.f32s.map(\.bitPattern))")
	print("\(what) f64 \(n.f64s.map(\.bitPattern))")
	print("\(what) some \(n.some.map { "Some(\($0))" } ?? "None")")
}

func printTail(_ read: () throws -> (Bytes, UInt64)) {
	do {
		let (bytes, at) = try read()
		print("tail \(String(decoding: bytes, as: UTF8.self)) \(at)")
	} catch let e as IoError {
		print("tail error \(e)")
	} catch {
		check(false, "tail throws its io::Error's message")
	}
}

/// Bytes in memory, read and seeked as a file is.
struct Memory: SeekableReader {
	let bytes: Data
	var at = 0

	init(_ bytes: Data) {
		self.bytes = bytes
	}

	mutating func read(into buffer: UnsafeMutableRawBufferPointer) throws -> Int {
		let n = min(buffer.count, bytes.count - at)
		buffer.copyBytes(from: bytes[at..<at + n])
		at += n
		return n
	}

	mutating func seek(offset: Int64, from origin: SeekOrigin) throws -> UInt64 {
		let base = switch origin {
		case .start: Int64(0)
		case .current: Int64(at)
		case .end: Int64(bytes.count)
		}
		at = Int(base + offset)
		return UInt64(at)
	}
}

/// An error whose description is its message, as Rust reads a Swift error's.
struct Failure: Swift.Error, CustomStringConvertible {
	let description: String
}

/// A reader whose reads fail, as the native transcript's does: each seek lands at 0.
/// A reader of nothing, which seeks anywhere from its start, as Rust's `Cursor` does.
struct Far: SeekableReader {
	func read(into buffer: UnsafeMutableRawBufferPointer) throws -> Int {
		0
	}

	func seek(offset: Int64, from origin: SeekOrigin) throws -> UInt64 {
		UInt64(offset)
	}

	func seek(start offset: UInt64) throws -> UInt64 {
		offset
	}
}

struct Broken: SeekableReader {
	func read(into buffer: UnsafeMutableRawBufferPointer) throws -> Int {
		throw Failure(description: "broken")
	}

	func seek(offset: Int64, from origin: SeekOrigin) throws -> UInt64 {
		0
	}
}

/// Sets its cell once released, as a closure Rust kept and released holds it.
final class Released: @unchecked Sendable {
	let cell: Cell<Bool>

	init(_ cell: Cell<Bool>) {
		self.cell = cell
	}

	deinit {
		cell.value = true
	}
}

// The futures' semantics beyond the transcript, each checked by an assertion.
func futures() {
	let channel = Channel.new()

	// The send lands from another thread while the receive waits.
	let payload = block {
		Thread.detachNewThread { try! channel.send(Bytes("blocked".utf8)) }
		return try await channel.recv()
	}
	check(text(payload) == "blocked", "recv returns the payload another thread sent")

	let q = Queue()

	// Resumed on its executor, never inside the wake.
	do {
		let got = Cell<String?>(nil)
		q.launch { got.value = text(try await channel.recv()) }
		q.drain()
		check(got.value == nil, "recv waits for a send")
		try! channel.send(Bytes("then".utf8))
		check(got.value == nil, "recv never resumes inside the wake")
		q.drain()
		check(got.value == "then", "recv resumes with the payload")
	}

	// A wake that lands while the future polls, before it returns pending, is kept: the
	// future polls again rather than waiting for a wake that already happened.
	do {
		let got = Cell<UInt32>(0)
		q.launch { got.value = try await yielded(7) }
		q.drain()
		check(got.value == 7, "a wake during the poll polls again")
	}

	// A future whose error is an object, which pends twice before throwing the handle its
	// poll wrote, whose kind reads where it was caught and which Rust then takes back by
	// value, closing it.
	do {
		check(block { try await foundLater(4) } == 8, "a fallible future returns Ok")
		let missing = block { () async -> IoError? in
			do {
				_ = try await foundLater(0)
			} catch let e as IoError {
				return e
			} catch {}
			return nil
		}
		check(missing != nil, "a future fails with an object")
		do {
			_ = try attemptIo(0, "", false)
			check(false, "attemptIo fails")
		} catch CallError<IoError>.err(let sync) {
			check(try! missing!.kind() == (try! sync.kind()) && String(reflecting: try! missing!.kind()) == "NotFound", "a future's object error reads its kind")
		} catch {
			check(false, "attemptIo threw \(error)")
		}
		check(try! failureKind(missing!) == "NotFound", "a future's object error goes back to Rust")
		do {
			_ = try missing!.kind()
			check(false, "a future's object error moved back is closed")
		} catch {
			let _: CheckError = error
		}
	}

	// A value that is not Send stays on the thread that made it: a use elsewhere throws, and
	// a release elsewhere drops it on its own thread at its next call. A future that is not
	// Send made from none lives on a home, so any executor awaits it.
	do {
		let held = Cell<Held?>(Held(Local.new()))
		let shared = try! held.value!.local.share()
		_ = try! held.value!.local.bump()
		check(try! shared.bump() == 2, "a shared local counts together")
		let got = Cell<UInt32>(0)
		q.launch { got.value = try await held.value!.local.later() }
		q.drain()
		check(got.value == 3, "a local's future runs on its thread")
		check(block { try await localLater(5) } == 10, "a future that is not Send made from none awaits anywhere")
		let thrown = Cell<String?>(nil)
		let done = DispatchSemaphore(value: 0)
		Thread.detachNewThread {
			do throws(CheckError) {
				_ = try held.value!.local.bump()
			} catch let e {
				thrown.value = "\(e.function): \(e.message)"
			}
			done.signal()
		}
		done.wait()
		check(
			thrown.value == "Local.bump: a value that is not Send is used on another thread than the one that made it",
			"a local used elsewhere throws: \(String(describing: thrown.value))"
		)
		let before = localsDropped()
		Thread.detachNewThread {
			held.value = nil
			done.signal()
		}
		done.wait()
		check(localsDropped() == before, "a local released elsewhere waits for its thread")
		check(try! shared.bump() == 4 && localsDropped() == before + 1, "a local released elsewhere drops on its thread")
	}

	// A future whose output is `None` is ready, not pending.
	do {
		let got = Cell<UInt32??>(nil)
		q.launch { got.value = .some(try await halved(3)) }
		q.drain()
		check(got.value == .some(nil), "a future ready with None returns nil")
		check(block { try await halved(4) } == 2, "a future ready with Some returns its value")
	}

	// A future runs on its caller's actor, never hopping off it and back.
	check(block { try await Probe().count(2) } == 4, "a future on an actor returns its value")

	// Cancelled between its wake and its poll, a receive loses nothing: the payload stays
	// for the next.
	do {
		let called = Cell(false)
		let threw = Cell(false)
		let task = q.launch {
			do {
				_ = try await channel.recv()
				called.value = true
			} catch is CancellationError {
				threw.value = true
			}
		}
		q.drain()
		try! channel.send(Bytes("kept".utf8))
		task.cancel()
		q.drain()
		check(!called.value && threw.value, "a cancelled receive throws CancellationError")
		let payload = block { try await channel.recv() }
		check(text(payload) == "kept", "a cancelled receive loses nothing")
	}

	// A stream's loop cancelled between its wake and its poll loses nothing: cancelling drops
	// the pending `next`'s future, so the payload stays for the next call.
	do {
		let streamed = Channel.new()
		let feed = Cell(try! streamed.feed().stream())
		let got = Cell(false)
		let threw = Cell(false)
		let task = q.launch {
			do {
				for try await _ in feed.value {
					got.value = true
				}
			} catch is CancellationError {
				threw.value = true
			}
		}
		q.drain()
		try! streamed.send(Bytes("kept".utf8))
		task.cancel()
		q.drain()
		check(!got.value && threw.value, "a cancelled stream's loop throws CancellationError")
		let payload = block { try await feed.value.next() }
		check(payload.map(text) == "kept", "a cancelled stream's loop loses nothing")
	}

	// A loop's iterator ends for good at nil or an error, calling `next` no more, while the
	// stream's own `next()` goes on as Rust's does.
	do {
		let streamed = Channel.new()
		let feed = Cell(try! streamed.feed().stream())
		for (end, after) in [("", "past the end"), ("!", "past an error")] {
			let loop = Cell(feed.value.makeAsyncIterator())
			try! streamed.send(Bytes(end.utf8))
			let ended = block { (try? await loop.value.next()) == nil }
			try! streamed.send(Bytes(after.utf8))
			let again = block { try await loop.value.next() }
			check(ended && again == nil, "a stream's iterator ends for good \(after)")
			let payload = block { try await feed.value.next() }
			check(payload.map(text) == after, "a stream goes on \(after)")
		}
	}

	// A task cancelled before its call takes nothing, even a payload ready at the first poll.
	do {
		let threw = Cell(false)
		try! channel.send(Bytes("ready".utf8))
		let task = q.launch {
			do {
				_ = try await channel.recv()
			} catch is CancellationError {
				threw.value = true
			}
		}
		task.cancel()
		q.drain()
		check(threw.value, "a cancelled task's receive throws")
		let payload = block { try await channel.recv() }
		check(text(payload) == "ready", "a cancelled task's receive takes nothing")
	}

	// An eager call whose callback cancels its task while it makes its future is never
	// polled: only the eager half logs.
	do {
		let task = Cell<Task<Void, Swift.Error>?>(nil)
		let log = CancelLog(task)
		let threw = Cell(false)
		task.value = q.launch {
			do {
				_ = try await emitLater(log, Bytes([1, 2]))
			} catch is CancellationError {
				threw.value = true
			}
		}
		q.drain()
		check(threw.value, "an eager call cancelled as it makes its future throws")
		check(log.lines.value == 2, "an eager call cancelled as it makes its future is never polled")
	}

	// Cancelling a task that waits for no wake resumes it.
	do {
		let threw = Cell(false)
		let task = q.launch {
			do {
				_ = try await channel.recv()
			} catch is CancellationError {
				threw.value = true
			}
		}
		q.drain()
		check(!threw.value, "recv waits for a send")
		task.cancel()
		q.drain()
		check(threw.value, "cancelling a waiting receive resumes it, throwing")
	}

	// An object whose last reference goes while a call awaits on it stays alive until the
	// call ends.
	do {
		let got = Cell<String?>(nil)
		let sender: Channel
		do {
			let other = Channel.new()
			sender = try! other.clone()
			q.launch { got.value = text(try await other.recv()) }
			q.drain()
		}
		try! sender.send(Bytes("held".utf8))
		q.drain()
		check(got.value == "held", "the call awaiting on an object holds it")
	}

	// Async closures Rust polls as futures, each run as a task of its own.
	do {
		let ran = Cell(false)
		check(block { try await after({ ran.value = true }, 4) } == 8 && ran.value, "Rust awaits an async closure")
	}
	do {
		let (stream, gate) = AsyncStream<Void>.makeStream()
		let got = Cell<UInt32>(0)
		q.launch { got.value = try await after({ for await _ in stream { break } }, 5) }
		q.drain()
		check(got.value == 0, "Rust waits on an async closure that waits")
		gate.yield(())
		until { q.drain(); return got.value != 0 }
		check(got.value == 10, "an async closure's end wakes Rust")
	}
	// The closure waits, so it pends whether or not its task has run yet, and the check
	// waits for the throw, wherever the task resumes.
	do {
		let (stream, gate) = AsyncStream<Void>.makeStream()
		let threw = Cell(false)
		q.launch {
			do {
				try await within(0) { for await _ in stream { break } }
			} catch is Api.Error {
				threw.value = true
			}
		}
		until { q.drain(); return threw.value }
		check(threw.value, "Rust gives up on an async closure")
		gate.finish()
	}
	do {
		let started = Cell(false)
		let cancelled = Cell(false)
		let task = q.launch {
			try await within(1000) {
				started.value = true
				do {
					try await Task.sleep(nanoseconds: 60_000_000_000)
				} catch {
					cancelled.value = true
				}
			}
		}
		q.drain()
		until { started.value }
		task.cancel()
		q.drain()
		until { cancelled.value }
		check(cancelled.value, "cancelling the call cancels the async closure's task")
	}
	// A waiter's poll of an async closure, which its future owns.
	do {
		let (stream, gate) = AsyncStream<Void>.makeStream()
		let done = Cell(false)
		q.launch {
			try await Waiter.pollFuture({ for await _ in stream { break } })
			done.value = true
		}
		q.drain()
		check(!done.value, "a waiter's poll waits on an async closure that waits")
		gate.yield(())
		until { q.drain(); return done.value }
		check(done.value, "an async closure's end wakes a waiter's poll")
	}
	do {
		let started = Cell(false)
		let cancelled = Cell(false)
		let task = q.launch {
			try await Waiter.pollFuture {
				started.value = true
				do {
					try await Task.sleep(nanoseconds: 60_000_000_000)
				} catch {
					cancelled.value = true
				}
			}
		}
		q.drain()
		until { started.value }
		task.cancel()
		q.drain()
		until { cancelled.value }
		check(cancelled.value, "cancelling a waiter's poll cancels the async closure it owns")
	}
	// Closures Rust keeps, released once Rust drops them, holding the only reference.
	do {
		let freed = Cell(false)
		let spawned = try! Spawned.new { [held = Released(freed)] in
			_ = held
			return 1
		}
		check(try! spawned.join() == 1, "a spawned closure runs")
		until { freed.value }
		check(freed.value, "Rust releases a kept closure once it drops it")
	}
	do {
		let freed = Cell(false)
		// Any Swift error crosses as its description, which Rust returns as its error.
		let stopped = block {
			try await drive(Moment.new(0, 1000)!) { [held = Released(freed)] _, _ in
				_ = held
				throw Failure(description: "failed")
			}
		}
		check(stopped == "failed", "a closure's error crosses as its description")
		until { freed.value }
		check(freed.value, "a future releases the closure it kept once it finishes")
	}
	print("futures ok")
}

/// What a Swift future holds, which says when it is released, as
/// `fixtures/api/examples/payloads.rs`'s `Countdown` says when it drops.
final class Dropped: Sendable {
	/// How many are alive, which a payload case waits to reach zero.
	static let live = Cell(0)

	let name: String

	init(_ name: String) {
		self.name = name
		Dropped.live.value += 1
	}

	deinit {
		print("drop \(name)")
		Dropped.live.value -= 1
	}
}

/// What a Swift future throws in place of its output.
struct Boom: Swift.Error {}

/// A Swift future of `output`, holding what says when it is released: once it ends, as a
/// Rust future Rust drops once it is done. A Swift caller holds a closure it passes until
/// the call returns, so the closure lets go of it itself.
func countdown<T: Sendable>(_ name: String, _ output: T) -> @Sendable () async throws -> T {
	let held = Cell<Dropped?>(Dropped(name))
	return {
		defer { held.value = nil }
		return output
	}
}

/// As `countdown`, but it throws `Boom`.
func boom(_ name: String) -> @Sendable () async throws -> UInt32 {
	let held = Cell<Dropped?>(Dropped(name))
	return {
		defer { held.value = nil }
		throw Boom()
	}
}

/// As `countdown`, but it ends only once its task is cancelled.
func pending(_ name: String) -> @Sendable () async throws -> UInt32 {
	let held = Cell<Dropped?>(Dropped(name))
	return {
		defer { held.value = nil }
		try await Task.sleep(nanoseconds: 60_000_000_000)
		return 0
	}
}

/// Each function taking a future of a concrete output, over Swift async functions of that
/// output, each line as `fixtures/api/examples/outputs.rs` prints it natively.
func outputs() {
	let q = Queue()
	func run(_ body: @escaping @Sendable () async throws -> String) {
		let line = Cell<String?>(nil)
		q.launch { line.value = try await body() }
		until {
			q.drain()
			return line.value != nil
		}
		print(line.value ?? "an outputs case never ended")
	}
	run { "widened \(try await widened { 21 })" }
	run { "quoted \(try await quoted { "moved" })" }
	run {
		let ttl = try! RustDuration(secs: 1, nanos: 500_000_000)
		return "located \(try await located { Label(name: "home", at: Point(x: 1, y: -2), ttl: ttl) })"
	}
	run { "located \(try await located { Label(name: "", at: nil, ttl: nil) })" }
	run { "adopted \(try await adopted { try! Counter.new("kept", 41) })" }
	run { "placed \(try await placed { () async throws(Api.Error) in Point(x: 3, y: 4) })" }
	run { "placed \(try await placed { () async throws(Api.Error) -> Point in throw .underflow(by: 5) })" }
	run {
		do {
			return "verified ok \(try await verified { () async throws(Api.Error) in })"
		} catch let error as Api.Error {
			return "verified error \(error)"
		}
	}
	run {
		do {
			return "verified ok \(try await verified { () async throws(Api.Error) in throw .overflow })"
		} catch let error as Api.Error {
			return "verified error \(error)"
		}
	}
	run { "framed \(try await framed { Bytes([1, 2, 3]) })" }
	run { "chunked \(try await chunked { Bytes([255, 0]) })" }
	run { "spanned \(try await spanned { RangeU32(start: 3, end: 7) })" }
	run { "gauged \(try await gauged { NeedleF32(level: 3.25) })" }
	print("packet \(callPacket { Packet(seq: 1, payload: Bytes([97, 98])) })")
	let some = callBatch { seq in
		PacketBatch(packet: Packet(seq: seq, payload: Bytes([97, 98])), parts: ["a", "bc"], tail: try FixedArray3([1, 2, 3]))
	}
	let none = callBatch { _ in nil }
	let failed = callBatch { _ in throw StringError(error: "oops") }
	let wrapped = callBatch { _ in _ = try fingerprint(""); return nil }
	check(wrapped == "0 hex digits, not 8".utf8.count, "a callback preserves the Rust error message")
	print("batch \(some) \(none) \(failed)")
}

/// What `within` makes of Swift futures, each line as `fixtures/api/examples/payloads.rs`
/// prints it natively. Swift's futures run as tasks, which Rust's polls do not step, so
/// how many polls an input takes is not Rust's to count: an input that is ready meets a
/// deadline far off, and one that never is misses a deadline of none. Each case waits for
/// its inputs' release before its line prints, since a cancelled task ends on an executor
/// of its own.
func payloads() {
	let q = Queue()
	func run(_ body: @escaping @Sendable () async throws -> String) {
		let line = Cell<String?>(nil)
		q.launch { line.value = try await body() }
		// A cancelled input's task ends on its own executor, which releases what it held.
		until {
			q.drain()
			return line.value != nil && Dropped.live.value == 0
		}
		print(line.value ?? "a payload case never ended")
	}
	@Sendable func timeout(_ error: Api.Error) -> String {
		check(error == .overflow, "within fails only by its deadline")
		return "timeout"
	}
	run {
		do {
			return "value ok \(try await within(1000, countdown("value", UInt32(7))))"
		} catch let error as Api.Error {
			return "value \(timeout(error))"
		}
	}
	run {
		do {
			return "late ok \(try await within(0, pending("late")))"
		} catch let error as Api.Error {
			return "late \(timeout(error))"
		}
	}
	run {
		do {
			return "text ok \(try await within(1000, countdown("text", "moved")))"
		} catch let error as Api.Error {
			return "text \(timeout(error))"
		}
	}
	run {
		do {
			try await within(1000, countdown("unit", ()))
			return "unit ok"
		} catch let error as Api.Error {
			return "unit \(timeout(error))"
		}
	}
	run { "awaited ok \(try await awaited(countdown("awaited", UInt32(9))))" }
	run {
		try await awaited(countdown("awaited unit", ()))
		return "awaited unit ok"
	}
	run { "nested ok \(try await awaited { try await awaited(countdown("nested", UInt32(4))) })" }
	run { "sent ok \(try await awaitedSend(countdown("sent", UInt32(6))))" }
	run { "both ok \(try await both(countdown("first", "dropped"), countdown("second", UInt32(5))))" }
	// An input that throws: its error is the input's own, apart from the deadline's, which
	// the call throws again.
	for name in ["failed", "got"] {
		run {
			do {
				return "\(name) ok \(try await within(1000, boom(name)))"
			} catch let error as Api.Error {
				return "\(name) \(timeout(error))"
			} catch is Boom {
				return "\(name) error boom"
			}
		}
	}
}

/// Wait up to five seconds for `done`, which another thread makes true.
func until(_ done: () -> Bool) {
	let deadline = Date().addingTimeInterval(5)
	while !done() && Date() < deadline {
		usleep(1000)
	}
}

// Threads calling one class at once: they contend for its hold count, so later calls hold
// it in the runtime's table instead, and its release, once they are done, still frees it.
func shared() {
	let gap = Gap.new(7, 3)
	let threads = 8
	let calls = 100_000
	let wrong = UnsafeMutablePointer<Int>.allocate(capacity: threads)
	wrong.initialize(repeating: 0, count: threads)
	DispatchQueue.concurrentPerform(iterations: threads) { t in
		for _ in 0..<calls where try! (gap.sum() != 10 || gap.clone().sum() != 10) {
			wrong[t] += 1
		}
	}
	check((0..<threads).allSatisfy { wrong[$0] == 0 }, "calls sharing a class read its value")
	wrong.deallocate()
}

// What frees an object or bytes: Swift's release of the last reference, at once. Returned
// bytes lend Rust's buffer until it and every slice of it are released.
func owned() {
	for n in 1023...1025 {
		let payload = Bytes((0..<n).map { UInt8(truncatingIfNeeded: $0) })
		let packet = nextPacket(Packet(seq: 1, payload: payload))
		check(packet.seq == 2 && packet.payload == payload, "a record's \(n) bytes cross both ways")
	}
	let before = dropped()
	do {
		let bytes = tokenBytes(1, 1025)
		check(dropped() == before, "returned bytes lend Rust's buffer")
		check(bytes == Bytes(repeatElement(UInt8(1), count: 1025)), "returned bytes read back")
	}
	check(dropped() == before + 1, "releasing returned bytes frees Rust's")
	do {
		let token = Token.new(2)
		check(try! token.idGet == 2, "a token reads back")
	}
	check(dropped() == before + 2, "releasing an object frees its handle")
	do {
		let part = tokenBytes(3, 1025).dropFirst()
		check(dropped() == before + 2, "a slice keeps Rust's buffer")
		check(part == Bytes(repeatElement(UInt8(3), count: 1024)), "a slice outlives the bytes it was cut from")
	}
	check(dropped() == before + 3, "releasing the last slice frees Rust's buffer")
	forward()
	check(dropped() == before + 5, "each forwarded payload drops once, with its last owner")
	print("owned ok")
}

/// Where `bytes` start.
func address(_ bytes: Bytes) -> UnsafeRawPointer? {
	bytes.withSpan { $0.withUnsafeBufferPointer { UnsafeRawPointer($0.baseAddress) } }
}

// A payload Rust returned, read and written back, whole and in a record: Rust takes a
// second owner of its own buffer each time, so the bytes stay where Rust put them.
func forward() {
	let fields = byteFields(true)
	check(try! checkFields(fields, fields, [fields], [fields]) == 16 * 128, "lists share Rust ranges")
	check(try! checkFields(fields, fields.asRef(), [fields], asRef_slice_ByteFields([fields])) == 16 * 128,
		"checked borrows share Rust ranges")
	let channel = Channel.new()
	let payload = tokenBytes(4, 64)
	let at = address(payload)
	try! channel.send(payload)
	let got = block { try await channel.recv() }
	check(address(got) == at && got.count == 64, "a payload sent back is Rust's own")
	var packet = nextPacket(Packet(seq: 1, payload: got))
	check(address(packet.payload) == at && packet.payload.count == 64, "a record carries a payload back as Rust's own")
	let part = packet.payload.dropFirst(8)
	try! channel.send(part)
	let sent = block { try await channel.recv() }
	check(address(sent) == at.map { $0 + 8 } && sent.count == 56, "a slice sent back is Rust's own")
	check(Bytes(sent.data) == sent && sent.data.count == 56, "Rust's bytes copy into a Data")
	try! packet.advance()
	check(packet.seq == 3 && packet.payload.first == 4 && got.first == 4, "writeback keeps the original bytes alive")
	// A few bytes `Data` holds inline, which pass back as Swift's.
	try! channel.send(tokenBytes(6, 3))
	check(block { try await channel.recv() } == Bytes([6, 6, 6]), "a short payload sent back reads back")
}

// Each breaks a contract Swift's compiler checks, so it fails to compile, built alone with
// its flag.
/// A digest of the bytes Rust lends, read in place.
struct ScanDigest: Scan {
	func scan(_ payload: Swift.Span<UInt8>, _ rest: Swift.Span<UInt8>?) -> UInt64 {
		var sum = UInt64(payload.count) << 32
		for i in payload.indices {
			sum += UInt64(payload[i])
		}
		guard let rest else { return sum + (1 << 48) }
		for i in rest.indices {
			sum += UInt64(rest[i]) * 256
		}
		return sum
	}
}

/// `bytes` in lowercase hex, two digits each.
func hex(_ bytes: some Sequence<UInt8>) -> String {
	bytes.map { String($0, radix: 16).leftPadded(2) }.joined()
}

/// An IP address's octets in hex, so their length shows its family.
func ipHex(_ ip: IpAddr) -> String {
	switch ip {
	case .v4(let ip): return ipHex(ip)
	case .v6(let ip): return ipHex(ip)
	}
}

func ipHex(_ ip: Ipv4Addr) -> String {
	hex(ip.octets)
}

func ipHex(_ ip: Ipv6Addr) -> String {
	hex(ip.octets)
}

/// A socket address as its IP's octets in hex, its port, flow label, and scope, each
/// IPv6's alone, apart by colons.
func socketHex(_ addr: SocketAddr) -> String {
	switch addr {
	case .v4(let v4): return socketHex(v4)
	case .v6(let v6): return socketHex(v6)
	}
}

func socketHex(_ v4: SocketAddrV4) -> String {
	"\(hex(v4.ip.octets)):\(v4.port)"
}

func socketHex(_ v6: SocketAddrV6) -> String {
	"\(hex(v6.ip.octets)):\(v6.port):\(v6.flowinfo):\(v6.scopeId)"
}

/// Whether `body` throws a `CheckError` from `function`.
func refused(_ function: String, _ body: () throws -> Void) -> Bool {
	do {
		try body()
		return false
	} catch let e as CheckError {
		return e.function == function
	} catch {
		return false
	}
}

/// A `RustDuration`'s conversions to and from `Swift.Duration`, which holds every one, and
/// those it refuses, each throwing.
func durations(_ rustMax: RustDuration) {
	let swiftMax = Duration.seconds(Int64.max) * 2 + .seconds(1) + .nanoseconds(999_999_999)
	check(rustMax.duration == swiftMax, "Rust's longest duration is a Swift.Duration")
	check(try! RustDuration(swiftMax) == rustMax, "Rust's longest Swift.Duration is a RustDuration")
	check(try! RustDuration(.nanoseconds(1_500_000_001)) == RustDuration(secs: 1, nanos: 500_000_001), "a duration converts")
	check(try! RustDuration(.zero) == .seconds(0) && RustDuration.seconds(0).duration == .zero, "zero converts")
	check(RustDuration.milliseconds(.max) == (try! RustDuration(secs: UInt64.max / 1000, nanos: 615_000_000)), "milliseconds are total")
	check(RustDuration.microseconds(1_000_001) == (try! RustDuration(secs: 1, nanos: 1000)), "microseconds are total")
	check(RustDuration.nanoseconds(.max).duration == .nanoseconds(Int64.max) * 2 + .nanoseconds(1), "nanoseconds are total")
	check(RustDuration.seconds(1) < (try! RustDuration(secs: 1, nanos: 1)), "durations order as Rust's")
	check(refused("RustDuration(secs:nanos:)") { _ = try RustDuration(secs: 0, nanos: 1_000_000_000) }, "a second's nanoseconds throw")
	check(refused("RustDuration(_:)") { _ = try RustDuration(.nanoseconds(-1)) }, "a negative duration throws")
	check(refused("RustDuration(_:)") { _ = try RustDuration(swiftMax + .nanoseconds(1)) }, "a duration past Rust's longest throws")
	check(refused("RustDuration(_:)") { _ = try RustDuration(.nanoseconds(1) / 2) }, "a part below a nanosecond throws")
	check(refused("RustDuration(_:)") { _ = try RustDuration(swiftMax + .nanoseconds(1) / 2) }, "past the longest by less than a nanosecond throws")
}


/// The conversions to and from each runtime type, which throw or return nil for a value
/// Rust's type cannot hold, and its protocols, which agree with Rust's.
func lossless() {
	check(sameString("a\u{0}é\u{10ffff}") == "a\u{0}é\u{10ffff}", "text crosses")
	// A path that is not UTF-8, which no String holds, keeps its bytes.
	let strayPath = PathBuf(bytes: Bytes([0xff]))
	check(strayPath.string == nil && PathBuf("a/é").string == "a/é", "a path's text is nil unless UTF-8")
	check(samePath(strayPath) == strayPath, "a path that is not UTF-8 crosses back")
	// Rust borrows a caller's span in place, and lends a closure each chunk of it in place.
	lend("abcde") { whole in
		let base = UInt64(UInt(bitPattern: whole.withUnsafeBufferPointer { $0.baseAddress }))
		let seen = try! visitChunks(whole, 2) { chunk in
			guard let chunk else { return 7 }
			let at = chunk.withUnsafeBufferPointer { UInt64(UInt(bitPattern: $0.baseAddress)) }
			return (at - base) * 1000 + UInt64(chunk[chunk.count - 1])
		}
		check(seen == [98, 2100, 4101, 7], "a closure reads each chunk of a caller's bytes in place")
	}
	nonisolated(unsafe) var kept: [Bytes] = []
	_ = lend("abc") { try! visitChunks($0, 2) { chunk in
		if let chunk {
			kept.append(Bytes(chunk))
		}
		return 0
	} }
	check(kept == [Bytes("ab".utf8), Bytes("c".utf8)], "a closure keeps lent bytes by copying them")
	let digest = scanned(ScanDigest(), Bytes("abcd".utf8))
	check(digest == (2 << 32) + 97 + 98 + (99 + 100) * 256 + (1 << 48), "a callback reads lent bytes and none")
	check(samePath(PathBuf(bytes: Bytes([0xff]))) == strayPath, "a caller's bytes make a path")
	let ip6 = Ipv6Addr(bits: U128(high: 1 << 48, low: 2))
	let addrs = [SocketAddr.v4(SocketAddrV4(ip: Ipv4Addr(bits: .max), port: .max)), .v6(SocketAddrV6(ip: ip6, port: 3))]
	// A key hashes by Rust's `Hash`, which agrees with its `==`.
	let a = try! Key.new("a")
	let b = try! Key.new("b")
	check(hashed(a) == hashed(try! Key.new("a")) && hashed(a) != hashed(b), "a key hashes as Rust's Hash does")
	let edge6 = Ipv6Addr(octets: [0xff, 0xff] + Array(repeating: 0, count: 13) + [1])!
	// Octets convert both ways, and only exactly as many as the family holds.
	check(Ipv4Addr(octets: [1, 2, 3, 4]) == Ipv4Addr(1, 2, 3, 4) && Ipv4Addr(1, 2, 3, 4).bits == 0x0102_0304, "IPv4 octets convert")
	check(Ipv6Addr(octets: edge6.octets) == edge6 && edge6.bits == U128(high: 0xffff << 48, low: 1), "IPv6 octets convert")
	check(Ipv4Addr(octets: [1, 2, 3]) == nil && Ipv6Addr(octets: [UInt8](repeating: 0, count: 4)) == nil, "octets of another length convert to nil")
	check(SocketAddr(ip: .v6(ip6), port: 3) == .v6(SocketAddrV6(ip: ip6, port: 3)) && addrs[1].ip == .v6(ip6) && addrs[0].port == .max, "a socket address is its IP and port")
}


/// `key`'s hash by Swift's own hasher, which `Hashable` uses.
func hashed(_ key: borrowing Key) -> Int {
	var hasher = Swift.Hasher()
	key.hash(into: &hasher)
	return hasher.finalize()
}

// Each breaks a contract, which must fail with a message naming it.
func broken(_ which: String) {
	#if os(Linux)
	if nodump() != 0 {
		perror("prctl")
		exit(1)
	}
	#endif
	switch which {
	// A lent return outliving its owner's change, which Rust checks.
	case "outlived":
		var meters = Meters.new()
		let first = try! meters.first()
		try! meters.clear()
		do {
			_ = try first.count()
		} catch let e {
			// Rust ran nothing, so its meters still clear.
			check(e.function == "Meter.count", "a check names its function")
			try! meters.clear()
			fatalError(e.description)
		}
	// A failed check in a protocol's member, `description` through interpolation, which
	// cannot throw, so traps.
	case "witness":
		let kept = closedRefusal()
		print("\(kept)")
	default:
		check(false, "no case \(which)")
	}
}

@main
struct Main {
	static func main() {
		let args = CommandLine.arguments.dropFirst()
		switch args.first {
		case nil: transcript()
		case "checks": checks()
		case "futures": futures()
		case "payloads": payloads()
		case "outputs": outputs()
		case "owned": owned()
		case "shared": shared()
		case let which?: broken(which)
		}
	}
}
