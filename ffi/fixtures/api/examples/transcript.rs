//! The script every language's test runs through its binding, run natively: each
//! transcript must match this one line for line.
//!
//! `main` is data as well as Rust: `tests/fixtures/transcript` reads it, in the subset its
//! module docs name, and writes it as each language's script. Each function defined here is
//! a language's own, hand-written beside its script under the same name: what tests its
//! idiom, such as futures and readers, or prints a value no two bindings shape alike.

use std::future::Future;
use std::ops::Bound;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use api::{
	Channel, Counter, Event, LIMIT, Label, Log, Logger, Message, Name, Node, Pair, Point, Registry, Shape, Size, Stack,
	Stamp, Tally, Tier, Undo, Version, Waiter, Window,
};
use bytes::Bytes;

/// One static, so Rust lends one string, as interning lends a binding's equal ones.
static LIT: &str = "lit";
static DER: &[u8] = b"der";

/// Keeps even levels, as each language's implementation does.
struct Print;

impl Log for Print {
	fn log(&self, level: u8, line: &str) -> bool {
		println!("log {level} {line}");
		level % 2 == 0
	}
}

impl Drop for Print {
	fn drop(&mut self) {
		println!("freed");
	}
}

/// An edit history whose methods each return their own digit, as each language's does.
struct Edits;

impl Undo for Edits {
	fn delete(&self, n: u32) -> u32 {
		n - 1
	}

	fn free(&self) -> u32 {
		2
	}

	fn r#type(&self) -> u8 {
		3
	}
}

fn main() {
	println!("limit {LIMIT}");

	let p = Point { x: 1, y: 2 }.offset(2, 3);
	println!("offset {} {}", p.x, p.y);
	println!("debug {p:?}");
	println!("eq {}", p == Point { x: 3, y: 5 });
	let d = Point::default();
	println!("default {} {}", d.x, d.y);

	let mut c = Counter::new("c", 5);
	println!("get {}", c.get());
	println!("name {}", c.name());
	match c.add(10) {
		Ok(v) => println!("add ok {v}"),
		Err(e) => println!("add err {e}"),
	}
	match c.add(2000) {
		Ok(v) => println!("add ok {v}"),
		Err(e) => println!("add err {e} {e:?}"),
	}
	match c.sub(20) {
		Ok(v) => println!("sub ok {v}"),
		Err(e) => println!("sub err {e} {e:?}"),
	}
	c.rename("d");
	println!("name {}", c.name());
	println!("is d {}", c.is("d"));
	let mut copy = c.clone();
	let _ = copy.add(1);
	println!("clone {} original {}", copy.get(), c.get());
	println!("debug {c:?}");
	let label = c.into_label(Some(p));
	println!("label {label:?}");
	let empty = api::Note {
		text: Some(String::new()),
	};
	println!("note {} {}", api::has_text(empty), api::has_text(api::Note::default()));

	let (below, above) = Counter::new("s", 7).split(5);
	println!(
		"split {} {} {} {}",
		below.name(),
		below.get(),
		above.name(),
		above.get()
	);
	let (only,) = api::only(Counter::new("o", 3));
	println!("only {} {}", only.name(), only.get());
	let (a, b, c, d) = api::widths(98305);
	println!("widths {a} {b} {c} {d}");
	for b in [2, 0] {
		match api::divide(7, b) {
			Ok((q, r)) => println!("divide {q} {r}"),
			Err(e) => println!("divide err {e}"),
		}
	}
	for n in [98305, 0] {
		match api::spread(n) {
			Some((a, b, c, d)) => println!("spread {a} {b} {c} {d}"),
			None => println!("spread none"),
		}
	}
	for needle in [&b"lo"[..], b"x"] {
		match api::find(b"hello", needle) {
			Some((at, len)) => println!("find {at} {len}"),
			None => println!("find none"),
		}
	}
	let rows = api::rows(&[Point { x: 1, y: 2 }, Point { x: 3, y: 3 }]);
	println!(
		"rows {}",
		rows.iter()
			.map(|(name, shape, p)| format!("{name} {shape:?} {} {}", p.x, p.y))
			.collect::<Vec<_>>()
			.join(", ")
	);
	// Each handle in a tuple moves in, as one taken by value does.
	let board = api::Board::new(vec![
		("low".to_string(), Counter::new("l", 1)),
		("high".to_string(), Counter::new("h", 9)),
	]);
	// The counters a board returns build another, each handle moved back in.
	let board = api::Board::new(board.into_counters());
	println!(
		"ranked {}",
		board
			.ranked()
			.map(|(name, counter)| format!("{name} {} {}", counter.name(), counter.get()))
			.collect::<Vec<_>>()
			.join(", ")
	);
	let best: Counter = board.best().into();
	println!("best {} {}", best.name(), best.get());
	// A map crosses as its pairs and a set as its items, which Rust collects in order, each
	// key once, the last kept.
	let atlas = api::Atlas {
		points: [("b", 1, 1), ("ab", 2, 3), ("b", 4, 4)]
			.into_iter()
			.map(|(name, x, y)| (name.to_string(), Point { x, y }))
			.collect(),
		ids: [3, 1, 3].into_iter().collect(),
	}
	.with("c", Point { x: 5, y: 6 });
	println!(
		"atlas {}; ids {}",
		atlas
			.points
			.iter()
			.map(|(name, p)| format!("{name} {} {}", p.x, p.y))
			.collect::<Vec<_>>()
			.join(", "),
		atlas.ids.iter().map(|id| format!("{id}")).collect::<Vec<_>>().join(" ")
	);
	// Another crate's error crosses as its message.
	for text in ["80", "x"] {
		match api::port(text) {
			Ok(port) => println!("port {port}"),
			Err(e) => println!("port err {e}"),
		}
	}
	let span = api::Span {
		bounds: (2, 10),
		named: Some(("s".to_string(), Shape::Square)),
	};
	let ((a, b), (c, d)) = api::halves(&span);
	println!("halves {a} {b} {c} {d} {span:?}");
	let (n, text) = api::swapped(("t".to_string(), 4));
	println!("swapped {n} {text}");
	for value in [None, Some((None,)), Some((Some(3),))] {
		println!("doubled {:?}", api::doubled(value));
	}
	// A borrowed or boxed tuple of one is a tuple, not its element.
	let lent: (Vec<u8>,) = (vec![1, 2],);
	let (lent,) = api::lent_back(&lent);
	let (boxed,) = *api::boxed_tuple(vec![3]);
	println!("lent back {lent:?} boxed {boxed:?}");
	// A borrowed string and an owned one share a tuple struct.
	println!(
		"title {:?} {:?} named {:?}",
		api::title(true),
		api::title(false),
		api::named("x")
	);

	// Each lent counter is a new handle to a clone.
	let mut registry = Registry::new(Counter::new("first", 1));
	println!("last {}", registry.last().is_some());
	registry.push(Counter::new("last", 2));
	let mut first = registry.first.clone();
	let _ = first.add(10);
	println!("first {} lent {}", registry.first.get(), first.get());
	let mut last = registry.last().unwrap().clone();
	let _ = last.add(10);
	println!("last {} lent {}", registry.last().unwrap().get(), last.get());
	// A closure lent for the call edits the first counter through a handle.
	let edited = registry.edit(|counter| {
		let _ = counter.add(5);
		counter.edited() && counter.get() == 6
	});
	println!("edit {edited} {}", registry.first.get());
	// A setter moves an object in, as assignment does.
	registry.first = Counter::new("second", 3);
	println!("set first {} {}", registry.first.get(), registry.first.name());
	println!("walk {}", api::walk(3, |cursor| cursor.at() * 2));
	println!("each {}", api::each(2, |at| println!("visit {at}")));
	println!("offset {}", api::offset(|| 7, 3));
	println!("shift {}", api::shift(|| 7, 4));

	let name = Name::owned("a".to_string());
	let mut joined = name.join(&Name::owned("b".to_string()));
	println!("joined {} {joined:?} {}", joined.as_str(), joined == name);
	joined.rename("c".to_string());
	println!("renamed {}", joined.as_str());
	let long = api::longer(joined, &Name::owned("dd".to_string()));
	println!("longer {}", long.as_str());
	println!("unnamed [{}]", api::unnamed().as_str());
	let (lit, again) = (Name::borrowed(LIT), Name::borrowed(LIT));
	let other = Name::borrowed("other");
	println!(
		"borrowed {} {} {}",
		lit.as_str(),
		lit.shares(&again),
		lit.shares(&other)
	);

	println!("total {}", api::total(2..5));
	println!("reach {}", api::reach(2, (), 5));
	println!(
		"scaled {} {} {}",
		api::scaled(u128::MAX, 1).map_or("none".to_string(), |v| format!("{v:032x}")),
		api::scaled((1 << 64) + 1, 1 << 63).map_or("none".to_string(), |v| format!("{v:032x}")),
		api::scaled(1 << 127, 2).map_or("none".to_string(), |v| format!("{v:032x}"))
	);
	let mut digest = api::Digest::new();
	digest.sum = api::fingerprint("deadbeef").unwrap();
	println!(
		"digest {} {} {}",
		hex(&digest.sum),
		hex(&digest.flipped([0xff, 0, 0xff, 0])),
		api::fingerprint("zz").unwrap_err()
	);
	let mut batch: api::Batch = api::Batch::new();
	let mut batch2 = api::pair();
	println!(
		"pushed {} {} {} {} {} paired {} {} {}",
		batch.push(1),
		batch.push(2),
		batch.push(3),
		batch.push(4),
		batch.push(5),
		batch2.push(1),
		batch2.push(2),
		batch2.push(3)
	);
	let emptied = api::drain(&mut batch);
	println!(
		"batch {} {emptied} {} {} {}",
		batch.capacity(),
		api::drain(&mut batch),
		batch2.capacity(),
		api::drain(&mut batch2)
	);
	println!(
		"capacities {} {}",
		api::capacities(&batch, &batch2),
		api::capacities(&batch2, &batch2)
	);
	let wide = api::widen(2..5, 1);
	println!("widen {} {}", wide.start, wide.end);
	println!(
		"count {} {} {} {} {}",
		api::count(2..5),
		api::count(2..=5),
		api::count(3..),
		api::count(..),
		api::count((Bound::Excluded(2), Bound::Included(4)))
	);
	println!("end {:?} {:?}", api::end(3), api::end(0));
	let (start, end) = api::ends(3);
	println!("ends {start:?} {end:?}");
	for n in [2, 5] {
		match api::below(n, 3) {
			Ok(n) => println!("below {n}"),
			Err((start, end)) => println!("below err {start:?} {end:?}"),
		}
	}
	let window = Window {
		range: 2..8,
		end: api::end(5),
	};
	println!("window {} {} {window:?}", window.contains(4), window.contains(6));

	println!("{}", api::greet("x", Shape::Square));
	println!("len {}", api::len(b"abc"));
	println!("hex {}", api::hex(Bytes::from_static(b"\xff\x00a")));
	println!("timed hex {}", api::timed_hex(Bytes::from_static(b"\xff\x00a")));
	println!("sample hex {}", api::sample_hex(&b"\xff\x00a"[..]));
	println!("queued hex {}", api::queued_hex(b"\xff\x00a".to_vec()));
	let tick = Label {
		name: "tick".to_string(),
		at: None,
		ttl: None,
	};
	println!("tick {}", api::tick_name(tick));
	let cedar = Label {
		name: "red cedar".to_string(),
		at: None,
		ttl: None,
	};
	println!("cedar blank {}", cedar.words().is_err());
	let rooted = Label {
		name: "rooted".to_string(),
		at: None,
		ttl: None,
	};
	println!("rooted {}", api::rooted_name(rooted));
	println!("stored {}", api::stored_text("stored"));
	let layer = Label {
		name: "layer".to_string(),
		at: None,
		ttl: None,
	};
	println!("layer {}", api::layer_name(layer));
	for event in [Event::Moved(p), Event::Named { name: "n".to_string() }, Event::Done] {
		println!("{}", api::describe(&event));
	}

	// A `Copy` handle passed by value is copied, so it stays usable.
	let stamp = Stamp::from_millis(2500);
	println!("secs {}", stamp.secs());
	println!("later {}", Stamp::from_millis(3000).later(stamp));
	println!("secs {}", stamp.secs());
	let whole: Stamp = stamp.whole().into();
	println!("whole {whole:?}");
	let mut message = Message::new(Some(stamp), Bytes::from_static(b"body"));
	println!("payload {}", String::from_utf8_lossy(&message.payload));
	println!("stamp {:?}", message.stamp.unwrap());
	println!("sent {}", message.sent());
	// Setters assign in place: the bytes are copied in, and a `Copy` value copied.
	let reset = Stamp::from_millis(4000);
	message.stamp = Some(reset);
	message.payload = Bytes::from_static(b"edited");
	println!("payload {}", String::from_utf8_lossy(&message.payload));
	println!("stamp {:?}", message.stamp.unwrap());
	println!("secs {}", reset.secs());
	message.stamp = None;
	println!("stamp {}", message.stamp.is_some());

	// A value past a word, copied across: a closure takes and returns one by value.
	let moment = api::Moment::new(1500, 1000).unwrap();
	println!("moment {} {}", moment.millis(), api::Moment::new(1, 0).is_none());
	let shifted = api::shifted(moment, |m| m.after(500));
	println!("shifted {} {}", shifted.millis(), shifted == moment.after(500));
	println!("wrapped {} {}", moment.after(u64::MAX).millis(), moment == shifted);

	// A `Clone` or `PartialEq` merely claiming to be derived runs as Rust's: no copy shares a
	// handle in place of the clone, and no comparison of bytes stands in for the equality.
	let fudged = api::Fudged::new(1);
	println!("fudged {} {}", fudged.clone().n(), fudged.n());
	let loose = api::Loose::new(1, 2);
	println!(
		"loose {} {} {}",
		loose == api::Loose::new(1, 3),
		loose == api::Loose::new(2, 2),
		loose.tag()
	);

	// A value with padding, or bytes that vary, is a handle, as no table says where padding is.
	let gap = api::Gap::new(7, 3);
	println!("gap {} {}", gap.sum(), gap == api::Gap::new(7, 3));
	let berth = api::Berth::new(Some(4));
	println!("berth {:?} {:?}", berth.at(), api::Berth::new(None).at());

	// A `Copy` type changed in place is a value, whose change reaches only the copy changed.
	let mut score = api::Score::of(2);
	let step = api::Score::of(3);
	score.add(step);
	score.add(step);
	println!("score {} {} {}", score.count(), step.doubled().count(), step.count());
	let mut copy = score;
	let taken = copy.take();
	println!("taken {taken} {} {}", copy.count(), score.count());
	let mut other = step;
	let before = copy.absorb(&mut other);
	println!(
		"absorbed {} {} {} {} {}",
		before.0,
		before.1,
		copy.count(),
		other.count(),
		step.count()
	);
	let mut hits = api::Hits::of(1, 2);
	let kept = hits;
	hits.add(api::Hits::of(10, 20));
	hits.hits = 7;
	println!(
		"hits {} {} {} {} {}",
		hits.hits,
		hits.misses,
		kept.hits,
		kept.misses,
		hits == kept
	);
	let mut counted = kept;
	let same = api::Hits::eq(&mut counted, kept);
	println!("counted {same} {}", counted.hits);
	// A packed value's fields are read into locals, as a reference to one is refused.
	let mut regs = api::Regs::new(1, u64::MAX, Point { x: 3, y: -4 });
	let saved = regs;
	regs.fcw = 9;
	regs.at = Point { x: 5, y: 6 };
	let fcw = regs.fcw;
	let wide = regs.wide;
	let at = regs.at;
	let tag = regs.tag;
	let old_fcw = saved.fcw;
	let old_wide = saved.wide;
	let old_at = saved.at;
	println!(
		"regs {fcw} {wide} {} {} {tag} {} {old_fcw} {old_wide} {} {} {}",
		at.x,
		at.y,
		regs.seed(),
		old_at.x,
		old_at.y,
		regs == saved
	);
	let mut extent = api::Extent::new(5, 3);
	let start = extent;
	let old = extent.slide(10);
	extent.start = extent.start + 1;
	println!(
		"extent {old} {} {} {} {}",
		extent.start,
		extent.end(),
		start.start,
		start.end()
	);
	let weighted = api::Weighted { score: step, weight: 4 };
	println!(
		"weighted {} {}",
		weighted.total(),
		weighted.score.count() + step.count()
	);
	// A checked mark beside bytes in a tuple and in a record lent, and bytes beside a move.
	let mut mark = api::Mark::of(1);
	mark.add(2);
	let parcel = api::Parcel {
		mark,
		payload: Bytes::from_static(b"abc"),
	};
	println!(
		"heft {}",
		api::heft(
			(mark, Bytes::from_static(b"ab")),
			&parcel,
			(Counter::new("w", 1), Bytes::from_static(b"abcd"))
		)
	);
	// A value's `&mut self` beside a checked handle.
	let mut noted = api::Score::of(2);
	let before = noted.note(&api::Mark::of(5));
	println!("noted {before} {}", noted.count());

	println!("kept {}", api::emit(Print, vec![1, 2, 3, 4]));
	// Each method its own table member, whatever C, C++, or Rust reads its name as.
	println!("undone {}", api::undone(Edits, 5));
	let logger = Logger::new(Box::new(Print));
	println!("write {}", logger.write("hi"));
	drop(logger);
	println!("dropped");
	let kept = api::filter(vec![1, 2, 3, 4], |level, line| {
		println!("filter {level} {line}");
		level > 2
	});
	println!("filtered {kept}");

	channel();

	// A recursive type is an object, made by its functions.
	let mut list = Node::new(1, None);
	list.push(2);
	println!("node {}", list.sum());
	match list.next.as_deref() {
		Some(next) => println!("node next {}", next.value),
		None => println!("node next none"),
	}

	let tally = Tally::new();
	tally.bump();
	println!("tally {} {}", tally.bump(), tally == tally);
	println!("both {}", api::bump_both(&tally, &tally));
	println!("peek {}", api::peek(&tally, |tally| tally.bump()));

	let area = api::grow(&dep::Area::new(Size { width: 2, height: 3 }), 1);
	let size = area.size();
	println!("area {} {} {}", size.width, size.height, area.pixels());

	// Generic types, each at the instances it infers, named by their arguments.
	let pair = Pair { left: 2u32, right: 5 };
	let swapped = pair.swap();
	println!(
		"pair {} {} sum {} {pair:?} {}",
		swapped.left,
		swapped.right,
		pair.sum(),
		pair == swapped
	);
	println!("even {} {}", pair.even(), Pair { left: 7u32, right: 7 }.even());
	// An instance renamed alone, beside another of `Pair` that keeps its name.
	let sized = api::tag(Size { width: 1, height: 2 }, 3);
	let flipped = sized.swap();
	println!("sized {} {} {flipped:?}", flipped.left, flipped.right.width);
	let beside = Pair { left: 258u32, right: 9 }.beside(sized.left);
	println!("beside {} {beside:?}", beside.left);
	let mut stack = Stack::new();
	stack.push(Counter::new("a", 1));
	stack.push(Counter::new("b", 2));
	let top = stack.pop().unwrap().get();
	println!(
		"stack {} {top} {} {}",
		stack.depth(),
		stack.pop().is_some(),
		stack.pop().is_none()
	);
	// Generic functions and methods, at each implementation of the trait bounding them.
	let from_point = Counter::seeded("p", Point { x: -3, y: 4 });
	let from_size = Counter::seeded("s", Size { width: 5, height: 6 });
	let from_counter = Counter::seeded("c", &from_point);
	let from_polar = Counter::seeded("q", api::polar::Point { turns: 1, distance: 2 });
	println!(
		"seeded {} {} {} {} past {} seeds {}",
		from_point.get(),
		from_size.get(),
		from_counter.get(),
		from_polar.get(),
		stack.depth_past(&Point { x: 1, y: 2 }),
		api::seeds::<Point>(&Size { width: 2, height: 3 })
	);

	// A trait implemented for `Point` and `&Point` apart: one instance.
	println!("weigh {}", api::weigh(Point { x: -1, y: 2 }));
	// A function named as the type it returns, and one named as a type it does not.
	let polar = api::polar::point(2).expect("a point off the origin");
	println!(
		"polar {} {} area {}",
		polar.distance,
		api::polar::point(0).is_none(),
		api::area(Size { width: 2, height: 3 })
	);
	// Two types whose paths join alike, the second kept apart where its path splits.
	println!(
		"wind {}",
		api::wind(api::PolarTurn { whole: 2 }, api::polar::Turn { part: 3 })
	);
	// Names that clash in some language, each kept apart there.
	let clash_span = api::clash::Span { width: 4 };
	let clash_store = api::clash::Store::new(7);
	println!(
		"clash {:?} {:?} {:?} span {} {} {clash_span} store {} {} audio {} {} nested {}",
		api::clash::Tone { hz: 440 },
		api::clash::TONE { db: 3 },
		api::Cancelled { step: 2 },
		clash_span.width(),
		clash_span.to_string(),
		clash_store.free(),
		clash_store.close(),
		api::clash::audio::encoder_finish(),
		api::clash::audio_encoder::finish(),
		api::clash::nested(Some(((1, 2), 3)), Some(((1, 2, 3),)))
	);
	// Instances that name each other, and one made only by an impl of it.
	let left = api::Left {
		value: api::Right { value: 1u8 },
	};
	let right = api::Right {
		value: api::Left { value: 2u8 },
	};
	println!("cross {} outer {}", api::cross(left, right), api::Outer::new(4).get());
	// A bound that outlives the call takes a value, and an instance only a constant names.
	println!("kept {} boxed {}", api::kept(Point { x: 1, y: -2 }), api::BOXED.value);
	println!("keep {}", api::keep(Point { x: 1, y: -2 }));
	let five = Point { x: 5, y: 2 };
	println!(
		"kept or {} {} keeper {}",
		api::kept_or::<Point>(Some(five)),
		api::kept_or::<Point>(None),
		api::keeper(five)
	);
	// Inferred instances taking a lent closure and a foreign implementation, and one only
	// its impl of a trait names.
	let sides = Pair { left: 2u32, right: 5 };
	println!("apply {}", api::apply(sides, |side| side * 3));
	println!("report {}", api::report(sides, Print));
	println!("wrapped {}", api::kept(api::Wrap { value: 4u32 }));
	println!("keeps {}", api::keeps(Print).value);

	// Its Drop runs when its last reference goes, not before. The count is the library's, which
	// outlives a run of the script that an app's hot reload repeats, so only the drops
	// since this point are printed.
	let before = api::dropped();
	let token = api::Token::new(7);
	println!("token {} dropped {}", token.id, api::dropped() - before);
	drop(token);
	println!("dropped {}", api::dropped() - before);

	// A field and the method of its name, each its own member.
	let mut retry = api::Retry::new(Some(5));
	println!("retry {:?} {} {}", retry.limit, retry.limit(), retry.delay());
	// The renamed field's setter, named as its getter.
	retry.limit = None;
	println!("retry {}", retry.limit());
	println!("slot {}", api::Slot::<u8>::new(200).value());

	// Foreign types: a URL parsed from text, socket addresses, OS paths, and `Vec`s.
	let base = url::Url::parse("https://example.com/a/b").unwrap();
	println!("url {base} host {:?}", api::host(&base));
	match api::resolve(base.clone(), "c?d") {
		Ok(url) => println!("resolve {url} {}", url == base),
		Err(err) => println!("resolve err {err}"),
	}
	match url::Url::parse("no scheme") {
		Ok(url) => println!("parse {url}"),
		Err(err) => println!("parse err {err}"),
	}
	let v4: std::net::SocketAddr = "127.0.0.1:8080".parse().unwrap();
	let v6: std::net::SocketAddr = "[::1%3]:443".parse().unwrap();
	println!("ports {:?}", api::ports(vec![v4, v6]));
	let peer = api::Peer {
		addr: v6,
		names: vec!["a".to_string(), "b".to_string()],
	}
	.next("c");
	println!("peer {peer:?} {:?}", peer.aliases());
	let lexicon = api::Lexicon::new();
	println!(
		"lexicon {:?} {:?} {:?}",
		lexicon.words(),
		lexicon.cows(),
		lexicon.lent()
	);
	println!("lent {:?} {:?} {:?}", lexicon.last(), lexicon.boxed(), lexicon.bytes());
	let file = api::file(std::path::Path::new("dir"), "f\\'\"\t");
	println!("file {}", escaped(&file));
	println!(
		"parents {}",
		api::parents(vec![file, std::path::PathBuf::from("/")])
			.iter()
			.map(|p| p.as_ref().map_or("none".to_string(), |p| escaped(p)))
			.collect::<Vec<_>>()
			.join(" ")
	);
	let words = api::words(" one two  three ");
	println!("words {} {words:?}", words.len());
	println!("sentence {} {}", api::sentence(Some(words)), api::sentence(None));
	println!("sentence {}|", api::sentence(Some(Vec::new())));
	println!("either {} {}", api::either(Some("abc")), api::either(None));
	println!(
		"prefixed {} {}",
		String::from_utf8(api::prefixed(b"cd", Some(b"ab"))).unwrap(),
		String::from_utf8(api::prefixed(b"cd", None)).unwrap()
	);
	println!(
		"coordinates {} {}",
		api::coordinates(Some(&Point { x: 2, y: 3 })),
		api::coordinates(None)
	);
	let (two, mut three) = (Counter::new("two", 2), Counter::new("three", 3));
	println!("plus {} {}", two.plus(Some(&three)), two.plus(None));
	println!(
		"add_to {} {} {}",
		two.add_to(Some(&mut three)),
		two.add_to(None),
		three.get()
	);
	let mut buf: Vec<u8> = b"0,".to_vec();
	api::put_number(1, &mut buf);
	api::put_number(23, &mut buf);
	println!("put_number {}", String::from_utf8(buf).unwrap());
	let mut entry: (Vec<u8>, u32) = (b"ab".to_vec(), 1);
	let count = api::push_counted(&mut entry, b'c');
	println!(
		"push_counted {count} {} {}",
		String::from_utf8(entry.0).unwrap(),
		entry.1
	);
	let mut buf: Bytes = Bytes::from_static(b"7x9");
	let first = api::digit(&mut buf).unwrap();
	let skipped = api::digit(&mut buf).is_err();
	println!(
		"digit {first} {skipped} {} {}",
		api::digit(&mut buf).unwrap(),
		buf.len()
	);
	let mut point = Point { x: 1, y: 2 };
	api::nudge(&mut point, 3);
	println!("nudge {} {}", point.x, point.y);
	let config = api::secure("h3");
	println!("secure {} {}", api::alpn_lent(&config), api::alpn(config.clone()));
	let cert = api::certify(b"der");
	println!(
		"cert {} {} {}",
		api::cert_len(&cert),
		String::from_utf8_lossy(&api::cert_der(cert)),
		api::chain_len(vec![api::certify(b"a"), api::certify(b"bc")])
	);
	// Another crate's trait objects: an `Arc`, taken back, and `&'static` ones, held by value.
	println!("resolver {}", api::resolved(api::resolver("r1")));
	let mut codecs = api::Codecs::new();
	println!("codecs {}", codecs.ids());
	codecs.list = reversed(codecs.list.clone());
	println!("codecs reversed {}", codecs.ids());
	// An I/O error, read where it was caught and taken back by Rust whole.
	let failure = api::failure("boom");
	println!(
		"failure {} {:?} {:?} {}",
		failure,
		failure.kind(),
		failure.raw_os_error(),
		api::failure_message(&failure)
	);
	println!("failure kind {}", api::failure_kind(failure));
	// Equal messages of different kinds, which a message alone would not tell apart.
	match api::attempt_io(0, "gone", false) {
		Ok(n) => println!("attempt_io {n}"),
		Err(missing) => match api::attempt_io(0, "gone", true) {
			Ok(n) => println!("attempt_io {n}"),
			Err(invalid) => {
				println!(
					"attempt_io {} {} {:?} {:?} {}",
					missing,
					invalid,
					missing.kind(),
					invalid.kind(),
					missing.kind() == invalid.kind()
				);
				println!("attempt_io kind {}", api::failure_kind(invalid));
			}
		},
	}
	// An OS error's code, read and then taken back.
	match api::attempt_io(13, "", false) {
		Ok(n) => println!("attempt_io {n}"),
		Err(err) => println!("attempt_io os {:?} {:?}", err.raw_os_error(), api::failure_code(err)),
	}
	// The same error through a dependency's re-export of `std::io::Result`.
	match api::attempt_futures_io(13) {
		Ok(n) => println!("attempt_futures_io {n}"),
		Err(err) => println!(
			"attempt_futures_io {:?} {:?}",
			err.raw_os_error(),
			api::failure_code(err)
		),
	}
	// A standard library value no type maps, in a handle.
	let unparsed = api::unparsed("x");
	println!(
		"unparsed {} {}",
		api::unparsed_message(&unparsed),
		api::unparsed_kind(unparsed)
	);
	// Iterators, passed as the arrays of their items.
	println!("sum_all {}", api::sum_all(vec![1u32, 2, 3].into_iter()));
	println!("weigh_all {}", api::weigh_all(vec![Counter::new("w", 3)].into_iter()));
	println!("offered_len {}", api::offered_len([&b"h3"[..], b"moq-00"].into_iter()));
	println!("join_words {}", api::join_words(["a", "b", "c"]));
	// Bytes that must be `'static`, interned.
	let der = api::Der::from_slice(DER);
	let again = api::Der::from_slice(DER);
	println!("der {} {}", String::from_utf8_lossy(&der.bytes()), der.shares(&again));
	let opaque: Bytes = Bytes::from_static(b"opaque");
	let from_bytes = api::Der::from_slice(&opaque);
	println!("der bytes {}", String::from_utf8_lossy(&from_bytes.bytes()));
	let session = api::resume("h3", 60).unwrap();
	println!("resume {} {}", session.alpn(), session.lifetime().seconds);
	println!("resume err {}", api::resume("", 60).err().unwrap());
	let mut meters = api::Meters::new();
	let first = meters.first();
	first.add(2);
	println!("lent {} {}", first.add(3), meters.first().count());
	meters.clear();
	println!("cleared {}", meters.first().count());
	meters.last.add(4);
	println!("field lent {}", meters.last.add(1));
	// An optional field that is not Clone, lent as `Some` of a handle.
	println!("spare {}", meters.spare.is_some());
	meters.spare = Some(api::Meter::default());
	meters.spare.as_ref().unwrap().add(5);
	println!("spare lent {}", meters.spare.as_ref().unwrap().add(1));
	let tallies = api::Tallies::new();
	tallies.first().bump();
	println!("tallied {}", tallies.first().bump());
	// A draft borrowing its ledger exclusively, through which its sheet's members are
	// reached by `Deref` and `DerefMut`.
	let mut ledger = api::Ledger::new();
	let mut draft = ledger.edit().unwrap();
	draft.title = "minutes".to_string();
	draft.write("first");
	println!(
		"draft {} {} {} {}",
		draft.title,
		draft.lines(),
		draft.describe(),
		draft.edited()
	);
	println!("committed {}", draft.commit());
	println!("ledger {} {}", ledger.title(), ledger.published());
	let draft = ledger.edit().unwrap();
	println!("read {} {}", draft.lines(), draft.edited());
	drop(draft);
	let mut draft = ledger.edit().unwrap();
	draft.write("second");
	drop(draft);
	println!("dropped {}", ledger.published());
	println!("receipt {}", ledger.receipt().count());
	let tab = ledger.tab();
	println!("tab {}", tab.ledger.published());
	println!("tab label {}", tab.label);
	drop(tab);
	// Members a `Deref` reaches: past an unexported target, beside a method of the same
	// name, and a field a method's path shares.
	let mut marker = api::Marker::new("m", 3, 5);
	marker.y = 7;
	println!(
		"forwarded {} {} {} {} [{}] [{}]",
		api::Pad::<u16>::wide().title(),
		api::Layered::new().lines(),
		marker.x,
		marker.y,
		api::Pad::<u8>::small().describe(),
		api::Pad::<u16>::wide().describe()
	);
	ledger.seal();
	println!("sealed {}", ledger.edit().err().unwrap());
	println!("chunks {:?}", api::chunks(b"abcde", 2));
	println!(
		"chunk lens {} {} {} {}",
		api::chunks(b"abcde", 2)
			.iter()
			.map(|c| format!("{}", api::len(c)))
			.collect::<Vec<_>>()
			.join(" "),
		api::held_count(Some((Counter::new("h", 4),)))
			.map_or("none".to_string(), |v| format!("{v} {}", api::len(b"ab"))),
		api::fingerprint(&format!("{}", api::len(b"abc"))).is_err(),
		api::sum_u32(&[ledger.published(), 1])
	);
	let counters = api::counters(vec!["x".to_string(), "y".to_string()]);
	println!(
		"counters {}",
		counters
			.iter()
			.map(|c| format!("{} {}", c.name(), c.get()))
			.collect::<Vec<_>>()
			.join(", ")
	);
	println!(
		"worth {} {}",
		api::worth(Some(counters), Box::new(api::counters(vec!["z".to_string()]))),
		api::worth(None, Box::default())
	);
	println!(
		"held {:?} {:?}",
		api::held_count(Some((Counter::new("h", 4),))),
		api::held_count(None)
	);
	let boxed = api::boxed_counter(Box::new(Some("b".to_string())));
	println!(
		"boxed {:?} {:?} {}",
		api::boxed_name(boxed),
		api::boxed_name(Box::new(None)),
		api::boxed_counter(Box::new(None)).is_none()
	);
	println!("less {}", api::less(5, 2));
	println!("sums {:?}", api::sums(vec![vec![1, 2], Vec::new(), vec![3]]));
	println!(
		"least {}",
		api::least(vec![[3, 1].into(), Default::default(), [2].into()])
			.iter()
			.map(|set| format!("{:?}", set.iter().collect::<Vec<_>>()))
			.collect::<Vec<_>>()
			.join(" ")
	);
	numbers("edges", &api::Numbers::edges());
	numbers("reversed", &api::Numbers::edges().reversed());
	let edges = api::Numbers::edges();
	let nan = api::Measure::new(f64::NAN, false);
	println!(
		"float equal {} {} {} {} {}",
		// Each value against itself, which a NaN it holds makes unequal.
		edges == edges,
		edges == api::Numbers::edges(),
		api::Numbers::zero(true) == api::Numbers::zero(false),
		nan == nan,
		api::Measure::new(-0.0, true) == api::Measure::new(0.0, false)
	);
	println!(
		"sum u32 {} {}",
		api::sum_u32(&[]),
		api::sum_u32(&[u32::MAX, u32::MAX, 2])
	);
	println!("doubled i64 {:?}", api::doubled_i64(&[i64::MIN, -1, 0, i64::MAX]));
	println!(
		"boxed floats {:?}",
		f64_bits(&api::boxed_floats(Box::new([
			-0.0,
			f64::from_bits(0x7ff8_0000_0000_0001)
		])))
	);
	let summed = api::summed([Point { x: 1, y: 2 }, Point { x: -4, y: 6 }]);
	let none = api::summed([]);
	println!("summed {} {} {} {}", summed.x, summed.y, none.x, none.y);
	println!(
		"longest {} {}",
		api::longest(["a".to_string(), "abc".to_string()]),
		api::longest([])
	);
	let words: [String; 2] = ["a".to_string(), "b".to_string()];
	println!("first of {:?} {:?}", api::first_of(&words), api::first_of(&[]));
	let limits = api::byte_limits(Bytes::from_static(b"a"), Bytes::from_static(b"bc"));
	let waits = api::Limits {
		low: std::time::Duration::from_millis(5),
		high: std::time::Duration::from_secs(2),
	};
	println!(
		"limits {} {} breadth {}",
		String::from_utf8_lossy(&limits.low),
		String::from_utf8_lossy(&limits.high),
		millis(api::breadth(waits))
	);
	let parts: [Bytes; 3] = [Bytes::from_static(b"ab"), Bytes::new(), Bytes::from_static(b"c")];
	println!(
		"joined {} {} read {}",
		String::from_utf8_lossy(&api::joined(&parts)),
		api::joined(&[]).len(),
		api::read_len(&b"hello"[..])
	);
	let doc: serde_json::Value = r#"{"b": [1, 2.5, null], "a": "\u00e9"}"#.parse().unwrap();
	println!("json {}", api::encode(&doc));
	println!(
		"cow {} {} {} {}",
		api::unescaped(r"a\b"),
		api::unescaped("plain"),
		api::unzeroed(&[1, 0, 2]).len(),
		api::unzeroed(&[3]).len()
	);
	let pair: serde_json::Value = "[1, 2]".parse().unwrap();
	let spot = api::Spot::deserialize(pair).unwrap();
	println!("spot {} {}", spot.x, spot.y);
	let text: serde_json::Value = "\"x\"".parse().unwrap();
	match api::Spot::deserialize(text) {
		Ok(spot) => println!("spot {} {}", spot.x, spot.y),
		Err(err) => println!("spot err {err}"),
	}
	println!("tagged {}", api::tagged(doc, "t"));
	println!(
		"entries {}",
		api::entries(
			[("b", "[1]"), ("a", "2")]
				.into_iter()
				.map(|(key, text)| (key.to_string(), text.parse().unwrap()))
				.collect(),
			"t",
		)
		.iter()
		.map(|(key, value)| format!("{key} {value}"))
		.collect::<Vec<_>>()
		.join(", ")
	);
	match "{\"a\":".parse::<serde_json::Value>() {
		Ok(doc) => println!("json parse {doc}"),
		Err(err) => println!("json parse err {err}"),
	}
	let site = api::Site::new(base);
	println!("site {} {}", site.home, site.home);

	// Slices, passed in and returned as clones, and the socket address of each family.
	println!("shapes {:?} greetings {:?}", api::Shape::ALL, api::GREETINGS);
	println!("both {:?} primes {:?}", api::Shape::BOTH, api::PRIMES);
	let trail = api::Trail::new(
		&[api::Point { x: 1, y: 2 }, api::Point { x: 3, y: 4 }],
		&["a".to_string(), "b".to_string()],
	);
	println!("trail {:?} {:?}", trail.points(), trail.labels());
	// Returned iterators, each collected at the call: drained labels are gone after.
	let mut trail = trail;
	println!(
		"iterated {:?} {:?} {:?}",
		trail.iter().collect::<Vec<_>>(),
		trail.names().collect::<Vec<_>>(),
		trail.bytes().collect::<Vec<_>>()
	);
	println!(
		"drained {:?} then {:?}",
		trail.drain().collect::<Vec<_>>(),
		trail.labels()
	);
	// A filter, collected at the call.
	println!(
		"beyond {}",
		trail
			.beyond(1)
			.map(|p| format!("{} {}", p.x, p.y))
			.collect::<Vec<_>>()
			.join(", ")
	);
	println!(
		"numbered {}",
		api::numbered(vec!["p".to_string(), "q".to_string()])
			.map(|c| format!("{} {}", c.name(), c.get()))
			.collect::<Vec<_>>()
			.join(", ")
	);
	let (v4, v6) = api::nexts("127.0.0.1:8080".parse().unwrap(), "[::1%3]:443".parse().unwrap());
	println!("nexts {} {}", socket_hex(v4.into()), socket_hex(v6.into()));
	// IP addresses of each family, printed as their bytes in hex, so their length shows their
	// family: an IPv4-mapped IPv6 stays IPv6 through each binding, and comes back as IPv4
	// only when Rust flips it.
	let (v4, v6) = api::next_ips("10.0.0.255".parse().unwrap(), "::ffff".parse().unwrap());
	let mapped = api::flip("127.0.0.1".parse().unwrap());
	let back = api::flip(mapped);
	let other = api::flip("::1".parse().unwrap());
	println!(
		"ips {} {} {} {} {}",
		ip_hex(v4.into()),
		ip_hex(v6.into()),
		ip_hex(mapped),
		ip_hex(back),
		ip_hex(other)
	);

	// Lossless round trips: each type's edge values, passed through Rust and back.
	println!(
		"lossless duration {} {} {} {}",
		seconds(api::same_duration(std::time::Duration::ZERO)),
		seconds(api::same_duration(std::time::Duration::from_nanos(1))),
		seconds(api::same_duration(std::time::Duration::from_nanos(i64::MAX as u64 + 1))),
		seconds(api::same_duration(std::time::Duration::MAX))
	);
	println!(
		"lossless u64 {} {} {}",
		api::same_u64(0),
		api::same_u64(1 << 63),
		api::same_u64(u64::MAX)
	);
	println!("lossless usize {} {}", api::same_usize(0), api::same_usize(usize::MAX));
	println!(
		"lossless isize {} {}",
		api::same_isize(isize::MIN),
		api::same_isize(isize::MAX)
	);
	println!(
		"lossless u128 {:032x} {:032x} {:032x}",
		api::same_u128(0),
		api::same_u128(1 << 64),
		api::same_u128(u128::MAX)
	);
	println!(
		"lossless char {:x} {:x} {:x} {:x}",
		code(api::same_char('\0')),
		code(api::same_char('\u{d7ff}')),
		code(api::same_char('\u{e000}')),
		code(api::same_char(char::MAX))
	);
	println!(
		"lossless path {} {}",
		path_hex(api::same_path(std::path::PathBuf::from("a/é"))),
		path_hex(api::same_path(unspelled()))
	);
	let v4 = api::same_socket_addr_v4(std::net::SocketAddrV4::new(std::net::Ipv4Addr::BROADCAST, u16::MAX));
	let v6 = api::same_socket_addr_v6(std::net::SocketAddrV6::new(
		std::net::Ipv6Addr::new(1, 0, 0, 0, 0, 0, 0, 2),
		3,
		u32::MAX,
		u32::MAX,
	));
	println!(
		"lossless socket {} {} {} {}",
		socket_hex(v4.into()),
		socket_hex(v6.into()),
		socket_hex(api::same_socket_addr(v4.into())),
		socket_hex(api::same_socket_addr(v6.into()))
	);
	// A key hashes by Rust's `Hash`: equal keys alike, and these two apart.
	let (a, b) = (api::Key::new("a"), api::Key::new("b"));
	println!(
		"key {} {}",
		a.hash_of() == api::Key::new("a").hash_of(),
		a.hash_of() == b.hash_of()
	);
	// A version orders by its derived `Ord`, and its `<` by `PartialOrd`, which agrees.
	let (v1, v2) = (Version { major: 1, minor: 2 }, Version { major: 1, minor: 10 });
	println!(
		"version {} {} {} {} {} {} {}",
		v1 < v2,
		v1 <= v2,
		v1 > v2,
		v1 >= v2,
		v1.cmp(&v2) as i8,
		v2.cmp(&v1) as i8,
		v1.cmp(&v1) as i8
	);
	// A quantity orders by its hand-written `PartialOrd`, which leaves two units unordered.
	let (m1, m2, g1) = (
		api::Quantity::new(1, 'm'),
		api::Quantity::new(2, 'm'),
		api::Quantity::new(1, 'g'),
	);
	println!(
		"quantity {} {} {} {} {} {} {} {} {}",
		m1 < m2,
		m1 <= m2,
		m1 > m2,
		m1 >= m2,
		m1 <= api::Quantity::new(1, 'm'),
		m1 < g1,
		m1 <= g1,
		m1 > g1,
		m1 >= g1
	);
	println!(
		"tier {} {} {} {} {}",
		Tier::Low < Tier::High,
		Tier::CompareTo < Tier::PartialCompareTo,
		Tier::Low >= Tier::Low,
		Tier::High.cmp(&Tier::Low) as i8,
		Tier::Low.cmp(&Tier::High) as i8
	);
	// A pass's handle is checked, so its comparisons can fail, yet it still orders by `Ord`.
	let (t1, t2) = (api::Pass::new(1), api::Pass::new(2));
	println!(
		"pass {} {} {} {} {}",
		t1 < t2,
		t1 >= t2,
		t1.cmp(&t2) as i8,
		t2.cmp(&t1) as i8,
		t1.cmp(&t1) as i8
	);
	// A rank's fields are named as the comparison methods, which each binding keeps apart.
	let ranked = api::Rank::Ranked {
		compare: 1,
		partial_compare: 2,
		compare_to: 3,
		partial_compare_to: 4,
	};
	println!(
		"rank {} {} {}",
		api::Rank::Unranked < ranked,
		ranked.cmp(&api::Rank::Unranked) as i8,
		ranked
			== api::Rank::Ranked {
				compare: 1,
				partial_compare: 2,
				compare_to: 3,
				partial_compare_to: 4
			}
	);
	println!(
		"lossless ip {} {}",
		ip_hex(api::same_ip_addr("255.255.255.255".parse().unwrap())),
		ip_hex(api::same_ip_addr("ffff::1".parse().unwrap()))
	);

	// Standard and common types: serde_json's map iterator, std's instant, and tracing's
	// level and its filter.
	println!(
		"sections {}",
		api::sections(
			[("b", "[1]"), ("a", "2")]
				.into_iter()
				.map(|(key, text)| (key.to_string(), text.parse().unwrap()))
				.collect(),
		)
		.map(|(key, value)| format!("{key} {value}"))
		.collect::<Vec<_>>()
		.join(", ")
	);
	let start = api::now();
	let end = api::later(start, std::time::Duration::from_millis(1500));
	println!(
		"instants {} {} {} {}",
		millis(api::since(end, start)),
		millis(api::since(start, end)),
		start == api::later(start, std::time::Duration::ZERO),
		start == end
	);
	// An instant lent inside an `Option`, which takes no handle.
	println!(
		"has_instant {} {}",
		api::has_instant(&Some(start)),
		api::has_instant(&None)
	);
	let mut verbosity = api::Verbosity::new(tracing::Level::WARN);
	println!(
		"verbosity {} {}",
		api::spell(verbosity.filter()),
		api::spell(api::louder(verbosity.filter()))
	);
	verbosity.level = tracing::Level::TRACE;
	println!(
		"verbosity {} {} {} {}",
		verbosity.level == tracing::Level::TRACE,
		api::spell(verbosity.filter()),
		api::spell(api::louder(verbosity.filter())),
		api::spell(api::louder(tracing::level_filters::LevelFilter::OFF))
	);

	println!("made {}", api::made(3, |n| format!("{n} times")));
	// A closure taking and returning `Copy` objects copies them, never running their `Clone`.
	let kept = api::Ticket::new(9);
	let given = api::reissue(api::Ticket::new(7), |t| api::Ticket::new(t.number() + 1)).number();
	let held = api::reissue(api::Ticket::new(7), |_| kept).number();
	println!("reissued {given} {held}, cloned {}", api::Ticket::clones());
	// A record's traits borrow the checked handle it holds.
	let nines = api::Mark::of(9);
	let (front, back) = (api::seat(nines, 1), api::seat(nines, 2));
	println!("seat {front:?} {} {}", front == front.clone(), front == back);
	drive();
	readers();
	streams();
	println!("non zeros {}", api::describe_non_zeros(api::non_zeros()));
	println!(
		"hop {:?} {:?} {:?}",
		api::next_hop(None),
		api::next_hop(Some(std::num::NonZero::new(1).unwrap())),
		api::next_hop(Some(std::num::NonZero::new(u64::MAX).unwrap()))
	);
	println!(
		"farther hop {}",
		api::farther_hop(Pair {
			left: std::num::NonZero::new(3u16).unwrap(),
			right: std::num::NonZero::new(u16::MAX).unwrap(),
		})
	);
	// A value that is not `Send`, all on this thread: a handle to a local's count, and a
	// local made from none.
	let local = api::Local::new();
	let shared = api::local_or_new(Some(&local));
	let bumped = local.bump();
	println!("local {bumped} {}", shared.bump());
	println!("local fresh {}", api::local_or_new(None).bump());
	println!("local either {}", api::bump_either(None, &shared));
	// A local made beside values that may hold no handle that is not `Send` is made where the
	// first one present stays, or with none where a local made from nothing would be, and
	// used and dropped there.
	let badged = api::Badged::default();
	let badge = api::Badged::default().badge;
	println!(
		"local by badges {} {}",
		api::local_by_badges(vec![]).bump(),
		api::local_by_badges(vec![badged]).bump()
	);
	println!(
		"local by badging {} {}",
		api::local_by_badging(&api::Badging::Blank).bump(),
		api::local_by_badging(&api::Badging::Badge(badge)).bump()
	);
	println!(
		"local by maybe {} {}",
		api::local_by_maybe(api::MaybeBadged { badge: None }).bump(),
		api::local_by_maybe(api::MaybeBadged { badge: Some(badge) }).bump()
	);
	println!(
		"local by pair {} {}",
		api::local_by_pair((1, None)).bump(),
		api::local_by_pair((2, Some(badge))).bump()
	);
	local_later(&local);
	// A `&mut self` method of a record and of a data enum writes back the caller's copy.
	let mut walk = api::Walk {
		taken: 1,
		last: "a".to_string(),
	};
	let before = walk.step(2, "b");
	println!("walk {before} {} {}", walk.taken, walk.last);
	let mut lamp = api::Lamp::Off;
	let on = lamp.toggle();
	println!("lamp {on} {}", lamp == api::Lamp::On { level: 1 });
	// A `()` error, which a language raises or returns as its runtime's unit error.
	match api::halve(6) {
		Ok(half) => println!("halve 6 {half}"),
		Err(_) => println!("halve 6 odd"),
	}
	match api::halve(7) {
		Ok(half) => println!("halve 7 {half}"),
		Err(_) => println!("halve 7 odd"),
	}
	// An `Arc` crosses as its object's handle, shared rather than copied, and an owned
	// handle's value moves into a new one.
	let pinboard = api::shared_pinboard();
	pinboard.post("a");
	println!(
		"pinboard {} {}",
		pinboard.take_posts(),
		api::is_shared_pinboard(pinboard, "b")
	);
	println!(
		"own pinboard {}",
		api::is_shared_pinboard(Arc::new(api::Pinboard::new()), "c")
	);
	println!("shared posts {}", api::shared_pinboard().take_posts());
	// An `Option` inside another, and an array checked for its length.
	println!(
		"given {} {} {}",
		api::given(None),
		api::given(Some(None)),
		api::given(Some(Some(3)))
	);
	println!("sum three {}", api::sum_three([1, 2, 3]));
	// The widest integers, a `Result` inside a list, and a `HashMap` each way.
	println!(
		"negated wide {} {}",
		api::negated_wide(170141183460469231731687303715884105727),
		api::negated_wide(-5)
	);
	println!("results {}", api::described(api::doubled_results(api::results(3))));
	println!("count of {}", api::count_of(api::word_counts("a b a"), "a"));
	println!(
		"path keys {}",
		api::path_keys([std::path::PathBuf::from("a")].into_iter().collect()).len()
	);
	println!(
		"socket keys {}",
		api::key_sockets_v4(
			[std::net::SocketAddrV4::new(std::net::Ipv4Addr::BROADCAST, u16::MAX)]
				.into_iter()
				.collect()
		)
		.len()
	);
	println!(
		"key blocks {}",
		api::key_blocks([vec![2, 1], vec![1, 2]].into_iter().collect()).len()
	);
	println!(
		"cell map {}",
		api::cell_map([(api::Cell { row: 1, col: 2 }, 3)].into_iter().collect()).len()
	);
}

struct Count(AtomicUsize);

impl Wake for Count {
	fn wake(self: Arc<Self>) {
		self.0.fetch_add(1, Ordering::Relaxed);
	}
}

/// A channel's futures, polled by hand: what each language says with its own futures.
fn channel() {
	timeout_output();
	let channel = Channel::new();
	let count = Arc::new(Count(AtomicUsize::new(0)));
	let waker = Waker::from(count.clone());
	let mut cx = Context::from_waker(&waker);
	{
		let mut recv = pin!(channel.recv());
		let first = recv.as_mut().poll(&mut cx);
		println!("recv pending {}", first.is_pending());
		channel.send(Bytes::from_static(b"hi"));
		println!("woken {}", count.0.load(Ordering::Relaxed));
		if let Poll::Ready(payload) = recv.as_mut().poll(&mut cx) {
			println!("recv {}", String::from_utf8_lossy(&payload));
		}
	}
	channel.send(Bytes::new());
	let mut recv = pin!(channel.recv_nonempty());
	match recv.as_mut().poll(&mut cx) {
		Poll::Ready(Ok(payload)) => println!("nonempty {}", payload.len()),
		Poll::Ready(Err(e)) => println!("nonempty err {e}"),
		Poll::Pending => println!("nonempty pending"),
	}
	let mut filled: Vec<String> = Vec::new();
	let mut fill4: api::Batch = api::Batch::new();
	if let Poll::Ready(v) = pin!(api::fill(&mut fill4, 9)).poll(&mut cx) {
		filled.extend(v.iter().map(u32::to_string));
	}
	let mut fill2 = api::pair();
	if let Poll::Ready(v) = pin!(api::fill(&mut fill2, 1)).poll(&mut cx) {
		filled.extend(v.iter().map(u32::to_string));
	}
	println!("fill {}", filled.join(" "));

	// The send happens at the call: the future is dropped unpolled.
	drop(channel.send_later(Bytes::from_static(b"eager")));
	let mut recv = pin!(channel.recv());
	if let Poll::Ready(payload) = recv.as_mut().poll(&mut cx) {
		println!("recv {}", String::from_utf8_lossy(&payload));
	}
	// The send happens at the call, and the future borrows the channel and the tag.
	let mut tagged = pin!(channel.tagged("tag"));
	if let Poll::Ready(text) = tagged.as_mut().poll(&mut cx) {
		println!("tagged {text}");
	}
	// So does a future borrowing an optional slice, which the export owns while it is pending.
	let items = [1u32, 2, 3];
	let mut itemized = pin!(channel.itemized(Some(&items)));
	if let Poll::Ready(count) = itemized.as_mut().poll(&mut cx) {
		println!("itemized {count}");
	}
	// Another crate's future borrowing its bytes, which the export owns while it is pending.
	let bytes = *b"abc";
	if let Poll::Ready(len) = pin!(api::byte_len(&bytes)).poll(&mut cx) {
		println!("byte_len {len}");
	}
	channel.send(Bytes::from_static(b"sized"));
	let mut sized = pin!(channel.recv_sized());
	if let Poll::Ready((payload, len)) = sized.as_mut().poll(&mut cx) {
		println!("sized {} {len}", String::from_utf8_lossy(&payload));
	}
	channel.notify(waker.clone());
	channel.send(Bytes::from_static(b"rung"));
	println!("woken {}", count.0.load(Ordering::Relaxed));
	if let Poll::Ready(payload) = channel.poll_take(&Waiter::new(waker.clone())) {
		println!("take {}", String::from_utf8_lossy(&payload));
	}
	channel.send(Bytes::from_static(b"measured"));
	if let Poll::Ready(Ok(len)) = channel.clone().poll_measure(&mut cx, 2) {
		println!("measure {len}");
	}
	channel.listen((), &cx);
	channel.send(Bytes::from_static(b"heard"));
	println!("woken {}", count.0.load(Ordering::Relaxed));
	let waiter = Waiter::new(waker.clone());
	waiter.waker().clone().wake();
	waiter.context().waker().clone().wake();
	println!("woken {}", count.0.load(Ordering::Relaxed));
}

/// The native ownership checks for a timeout wrapping a value-producing input.
fn timeout_output() {
	use std::future::{pending, ready};
	use std::sync::mpsc;

	let mut cx = Context::from_waker(Waker::noop());
	let before = api::dropped();
	let mut success = Box::pin(api::within(0, ready(api::Token::new(u32::MAX))));
	let Poll::Ready(Ok(token)) = success.as_mut().poll(&mut cx) else {
		panic!("a ready input wins at the deadline");
	};
	drop(success);
	assert_eq!(token.id, u32::MAX);
	assert_eq!(api::dropped(), before);
	drop(token);
	assert_eq!(api::dropped(), before + 1);

	let now = Stamp::from_millis(u64::MAX);
	let past = Stamp::from_millis(1);
	let mut at = pin!(api::within_at(now, past, ready(u64::MAX)));
	assert!(matches!(at.as_mut().poll(&mut cx), Poll::Ready(Ok(u64::MAX))));
	let mut at = pin!(api::within_at(now, past, pending::<u64>()));
	assert!(matches!(
		at.as_mut().poll(&mut cx),
		Poll::Ready(Err(api::Error::Overflow))
	));
	let input = ready(Err::<u64, _>(api::Error::Overflow));
	let mut at = pin!(api::within_at(now, past, input));
	assert!(matches!(
		at.as_mut().poll(&mut cx),
		Poll::Ready(Ok(Err(api::Error::Overflow)))
	));

	let held = api::Token::new(1);
	let unpolled = api::within(1, async move {
		pending::<()>().await;
		held
	});
	drop(unpolled);
	assert_eq!(api::dropped(), before + 2);

	// A producer that finishes after the timeout still owns the undelivered output.
	let (send, receive) = mpsc::channel::<api::Token>();
	let input = std::future::poll_fn(move |_| match receive.try_recv() {
		Ok(token) => Poll::Ready(token),
		Err(mpsc::TryRecvError::Empty) => Poll::Pending,
		Err(mpsc::TryRecvError::Disconnected) => panic!("producer dropped before the timeout"),
	});
	let timeout = api::within(0, input);
	{
		let mut timeout = pin!(timeout);
		assert!(matches!(
			timeout.as_mut().poll(&mut cx),
			Poll::Ready(Err(api::Error::Overflow))
		));
	}
	let late = send
		.send(api::Token::new(2))
		.expect_err("timeout dropped the receiver")
		.0;
	assert_eq!(api::dropped(), before + 2);
	drop(late);
	assert_eq!(api::dropped(), before + 3);
}

/// A kept closure: called again at the instant it asks for, then once its waiter wakes.
fn drive() {
	let start = api::Moment::new(0, 1000).unwrap();
	let mut calls = 0;
	let mut drive = pin!(api::drive(start, |now: api::Moment, waiter: &Waiter| {
		calls += 1;
		match calls {
			1 => Ok(Some(now.after(5))),
			2 => {
				println!("drive {}", now.millis() - start.millis());
				waiter.waker().wake_by_ref();
				Ok(None)
			}
			_ => Err(format!("stopped after {calls}")),
		}
	}));
	let waker = Waker::from(Arc::new(Count(AtomicUsize::new(0))));
	let mut cx = Context::from_waker(&waker);
	let stopped = loop {
		if let Poll::Ready(stopped) = drive.as_mut().poll(&mut cx) {
			break stopped;
		}
	};
	println!("drive {stopped}");
}

/// Readers each language implements: one over bytes, one whose reads fail, and a seek
/// from the start past `i64::MAX`, which reaches the reader whole, as `Cursor` takes one.
fn readers() {
	match api::tail(&mut std::io::Cursor::new(b"hello world"), 5) {
		Ok((tail, at)) => println!("tail {} {at}", String::from_utf8_lossy(&tail)),
		Err(err) => println!("tail error {err}"),
	}
	match api::tail(&mut Broken, 5) {
		Ok((tail, at)) => println!("tail {} {at}", String::from_utf8_lossy(&tail)),
		Err(err) => println!("tail error {err}"),
	}
	match api::seek_to(&mut std::io::Cursor::new(Vec::<u8>::new()), u64::MAX) {
		Ok(at) => println!("sought {at}"),
		Err(err) => println!("sought error {err}"),
	}
}

/// Streams, each iterated in its language's own protocol: to its end, left early, and to
/// an error, past which the stream goes on.
fn streams() {
	let mut counts = Vec::new();
	let mut countdown = api::Countdown::new(3);
	while let Some(count) = finish(countdown.next()) {
		counts.push(count.to_string());
	}
	println!("countdown {}", counts.join(" "));
	// A loop left early takes nothing past the item it stopped at.
	let mut countdown = api::Countdown::new(5);
	while let Some(count) = finish(countdown.next()) {
		if count == 4 {
			break;
		}
	}
	println!("countdown after break {}", finish(countdown.next()).unwrap());
	// Each payload sends the next, which `!` fails and an empty one ends.
	let channel = Channel::new();
	let mut feed = channel.feed();
	for first in ["a", "c"] {
		channel.send(Bytes::from_static(first.as_bytes()));
		loop {
			match finish(feed.next()) {
				Ok(Some(payload)) => {
					println!("feed {}", String::from_utf8_lossy(&payload));
					let reply: &'static str = match &payload[..] {
						b"a" => "b",
						b"b" => "!",
						_ => "",
					};
					channel.send(Bytes::from_static(reply.as_bytes()));
				}
				Ok(None) => {
					println!("feed end");
					break;
				}
				Err(err) => {
					println!("feed error {err}");
					break;
				}
			}
		}
	}
}

/// Futures of a value that is not `Send`, polled on this thread until each is ready.
fn local_later(local: &api::Local) {
	println!("local later {}", finish(api::local_or_new_later(Some(local))).bump());
	println!("local later fresh {}", finish(api::local_or_new_later(None)).bump());
}

/// `future`'s output, polled on this thread until it is ready.
fn finish<F: std::future::Future>(future: F) -> F::Output {
	let mut future = pin!(future);
	let mut cx = Context::from_waker(Waker::noop());
	loop {
		if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
			return output;
		}
	}
}

/// A path no Rust string spells: on Unix and WASI, bytes that are not UTF-8; on Windows, a
/// lone surrogate, which is WTF-8's `ed a0 80`.
#[cfg(any(unix, target_os = "wasi"))]
fn unspelled() -> std::path::PathBuf {
	api::stray()
}

/// A path no Rust string spells: on Unix and WASI, bytes that are not UTF-8; on Windows, a
/// lone surrogate, which is WTF-8's `ed a0 80`.
#[cfg(windows)]
fn unspelled() -> std::path::PathBuf {
	<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0xd800]).into()
}

/// Lowercase hex of `bytes`, two digits each.
fn hex(bytes: &[u8]) -> String {
	bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A path's bytes as `escape_ascii` prints them.
fn escaped(path: &std::path::Path) -> String {
	path.as_os_str().as_encoded_bytes().escape_ascii().to_string()
}

/// A path's bytes in hex.
fn path_hex(path: std::path::PathBuf) -> String {
	hex(path.as_os_str().as_encoded_bytes())
}

/// A duration as its seconds and nine digits of nanoseconds.
fn seconds(d: std::time::Duration) -> String {
	format!("{}.{:09}", d.as_secs(), d.subsec_nanos())
}

/// A duration in whole milliseconds.
fn millis(d: std::time::Duration) -> u64 {
	d.as_millis() as u64
}

/// A char's code point.
fn code(c: char) -> u32 {
	c.into()
}

/// The list reversed.
fn reversed(mut list: Vec<&'static dyn tls::held::Codec>) -> Vec<&'static dyn tls::held::Codec> {
	list.reverse();
	list
}

/// Each float's bits.
fn f64_bits(floats: &[f64]) -> Vec<u64> {
	floats.iter().map(|f| f.to_bits()).collect()
}

/// A socket address as its IP's bytes in hex, its port, flow label, and scope, each
/// IPv6's alone, apart by colons.
fn socket_hex(addr: std::net::SocketAddr) -> String {
	match addr {
		std::net::SocketAddr::V4(v4) => format!("{}:{}", hex(&v4.ip().octets()), v4.port()),
		std::net::SocketAddr::V6(v6) => format!(
			"{}:{}:{}:{}",
			hex(&v6.ip().octets()),
			v6.port(),
			v6.flowinfo(),
			v6.scope_id()
		),
	}
}

/// An address's bytes in hex, so the length shows its family.
fn ip_hex(ip: std::net::IpAddr) -> String {
	match ip {
		std::net::IpAddr::V4(v4) => hex(&v4.octets()),
		std::net::IpAddr::V6(v6) => hex(&v6.octets()),
	}
}

/// Print each of `numbers`' lists, its floats as their bits.
fn numbers(what: &str, numbers: &api::Numbers) {
	println!("{what} u16 {:?}", numbers.u16s);
	println!("{what} u32 {:?}", numbers.u32s);
	println!("{what} u64 {:?}", numbers.u64s);
	println!("{what} i8 {:?}", numbers.i8s);
	println!("{what} i16 {:?}", numbers.i16s);
	println!("{what} i32 {:?}", numbers.i32s);
	println!("{what} i64 {:?}", numbers.i64s);
	println!(
		"{what} f32 {:?}",
		numbers.f32s.iter().map(|f| f.to_bits()).collect::<Vec<_>>()
	);
	println!(
		"{what} f64 {:?}",
		numbers.f64s.iter().map(|f| f.to_bits()).collect::<Vec<_>>()
	);
	println!("{what} some {:?}", numbers.some);
}

/// A reader whose reads fail, as each language's broken one does: each seek lands at 0.
struct Broken;

impl std::io::Read for Broken {
	fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
		Err(std::io::Error::other("broken"))
	}
}

impl std::io::Seek for Broken {
	fn seek(&mut self, _: std::io::SeekFrom) -> std::io::Result<u64> {
		Ok(0)
	}
}
