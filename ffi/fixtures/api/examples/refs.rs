//! What C's `refs` case prints, natively: borrows each `_ref` function returns, used through
//! other `_ref` functions, as Rust's borrow checker accepts them.

use api::{
	Book, Counter, Folio, Leaf, Meter, Meters, Moor, Node, Shelf, classic, fallen, first_over, first_word, head,
	heavier, interned_name, thicker,
};

fn main() {
	for _ in 0..4 {
		let (at, len) = api::find(b"abcde", b"bc").unwrap();
		println!("match {at} {len}");
	}
	let fields = api::byte_fields(true);
	let batch = std::slice::from_ref(&fields);
	for _ in 0..2 {
		let total = api::check_fields(api::byte_fields(true), &fields, batch.to_vec(), batch);
		println!("fields {total}");
	}
	let words = [7, 11];
	println!("words {} {}", api::sum_u32(&words), api::sum_u32(&words));
	println!("parse {}", api::parse_cert("").unwrap_err());
	let mut book = Book::new("abcde", 1);
	for input in [b"abcde".as_slice(), book.title().as_bytes()] {
		let seen = api::visit_chunks(input, 3, |chunk| api::len(chunk.unwrap_or_default()) as u64);
		println!("chunks {} {} {}", seen[0], seen[1], seen[2]);
	}
	book.retitle("after");
	println!("unchanged {}", book.title());
	let mut values = [api::Fudged::new(7), api::Fudged::new(11)];
	// Reserve the same slots as C. A duplicate prevents taking ownership of any.
	let duplicate = values.get_disjoint_mut([0, 1, 0]).is_err();
	println!("duplicate {duplicate} retained {} {}", values[0].n(), values[1].n());
	let copies = values.to_vec();
	println!("copies {} {}", copies[0].n(), copies[1].n());
	let seat = api::seat(api::Mark::of(3), 5);
	println!("seat {}", seat.count());
	let mut label = api::Label {
		name: "cedar".into(),
		at: None,
		ttl: None,
	};
	let name = api::label_name(&label);
	println!("label name {} {}", api::text_of(name), api::text_of(name));
	println!("cow {}", api::cow_words(&label)[0]);
	api::rename_label(&mut label, "ash".into());
	println!("renamed {}", api::label_name(&label));
	let ticket = *api::first_ticket(&[api::Ticket::new(7)], &api::Ticket::new(5));
	println!("ticket {} clones {}", ticket.number(), api::Ticket::clones());
	let word = api::Word::fixed();
	println!("word view {}", api::read_word(api::word_view(&word)));
	let points = vec![api::Point { x: 1, y: 2 }, api::Point { x: 3, y: 4 }];
	let tail = api::suffix(api::points_view(&points));
	println!("points {} {} {}", tail.len(), api::suffix(tail).len(), tail[0].x);
	println!("array {:?}", api::array_view(&[5, 6, 7]));
	println!("vec {:?}", api::vec_view(&vec![8, 9]));
	println!("shared {:?}", api::bytes_view(&bytes::Bytes::from_static(&[10, 11])));
	let mut a = api::Score::of(13);
	let mut b = api::Score::of(17);
	let before = a.absorb(&mut b);
	println!("absorb {before:?} {} {}", a.count(), b.count());
	let pinned = api::Pinned::new(42);
	let tally = pinned.tally();
	println!("part {}", pinned.part().value);
	println!("tally {} {}", tally.bump(), &api::Tally::new() == tally);
	for _ in 0..2 {
		let mut local = api::Local::new();
		let view = local.view();
		println!("local {} {}", view.bump(), api::bump_either(None, view));
		println!("exclusive {}", local.view_mut().bump());
	}
	let mut left = Book::new("left", 10);
	let right = Book::new("right", 20);
	let (a, b, pages) = api::catalog(&left, &right, false).unwrap();
	println!("catalog {} {pages}", a.pages());
	left.retitle("changed");
	println!("remaining {}", b.unwrap().pages());
	let err = api::catalog(&left, &right, true).unwrap_err();
	drop(left);
	println!("error {}", err.pages());
	let mut pair = Shelf::new("pair");
	pair.add(Book::new("one", 1));
	pair.add(Book::new("two", 2));
	let (a, b) = api::pair_mut(&mut pair);
	for poll in [false, true] {
		let leaves = (Leaf::new("a"), Leaf::new("bb"));
		let mut future = Box::pin(api::read_later(a, b, &leaves.0, &leaves.1));
		if poll {
			let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
			assert!(future.as_mut().poll(&mut cx).is_pending());
			assert!(future.as_mut().poll(&mut cx).is_pending());
			assert_eq!(future.as_mut().poll(&mut cx), std::task::Poll::Ready(6));
		}
		drop(future);
		drop(leaves);
		println!("released {} {} {}", a.pages(), b.pages(), fallen());
	}
	let mut shelf = Shelf::new("fiction");
	shelf.add(Book::new("dune", 412));
	shelf.add(Book::new("emma", 474));
	let first = shelf.book(0);
	println!("book {} {}", first.title(), first.pages());
	println!("label {}", shelf.label());
	let second = shelf.book_mut(1);
	second.retitle("persuasion");
	println!("retitled {}", second.title());
	let thick = thicker(shelf.book(0), shelf.book(1));
	println!("thicker {} {}", thick.title(), thick.pages());
	let copy = thick.clone();
	println!("cloned {} {:?} {}", copy.title(), thick, copy == *thick);
	let other = Book::new("hamlet", 100);
	let over = first_over(&shelf, &other);
	drop(other);
	println!("first over {}", over.title());
	println!("same {}", shelf.book(0).same(&Book::new("dune", 1)));
	let spare = Shelf::new("spare");
	let genre = spare.genre;
	drop(spare);
	println!("genre {genre}");
	let text = String::from("hello wide world");
	let word = first_word(&text);
	println!("word {word} {}", first_word(word));
	let bytes = vec![1u8, 2, 3];
	println!("head {:?}", head(&bytes, 2));
	println!("interned {}", interned_name("kept"));
	println!("bytes {:?}", head(word.as_bytes(), 3));
	let title = String::from("persuasion");
	println!("titled {}", shelf.titled(&title).pages());
	let whole = String::from("one two");
	println!("tail {}", first_word(&whole[4..]));
	let iliad = classic();
	println!("classic {} {}", iliad.title(), iliad.pages());
	let folio = Folio::new(1, "folio");
	let dock = folio.dock;
	drop(folio);
	println!("dock {} {}", dock.set(), dock.set());
	println!(
		"find {:?} {:?}",
		shelf.find("dune").map(Book::pages),
		shelf.find("nope").map(Book::pages)
	);
	println!(
		"first title {:?} {:?}",
		shelf.first_title(),
		Shelf::new("empty").first_title()
	);
	let tucked = shelf.tuck(Leaf::new("first"), Leaf::new("second"));
	println!("tucked {tucked} {}", fallen());
	let node = Node::new(1, Some(Box::new(Node::new(2, None))));
	let next = node.next.as_deref();
	println!(
		"next {:?} {:?}",
		next.map(|next| next.value),
		next.and_then(|next| next.next.as_deref()).map(|after| after.value)
	);
	let mut meters = Meters::new();
	let unspared = meters.spare.as_ref().map(Meter::count);
	meters.spare = Some(Meter::default());
	println!(
		"spare {unspared:?} {:?}",
		meters.spare.as_ref().map(|spare| spare.add(3))
	);
	let (light, heavy) = (Counter::new("light", 1), Counter::new("heavy", 2));
	println!("heavier {}", heavier(&light, &heavy).get());
	let escaped: &'static mut api::Hasp = Moor::new(true).hasp;
	let moor = Moor::new(false);
	let other = Moor::new(false);
	assert!(escaped.set());
	assert!(!other.hasp.set());
	let moored = &*moor.hasp;
	assert!(!std::ptr::eq(moored, other.hasp));
	println!("moored {} {}", moored.set(), moored.set());
	let mut scratch = api::Scratch::new("ab cd");
	println!("bytes mut {:?}", head(scratch.bytes_mut(), 2));
	println!("text mut {}", first_word(scratch.text_mut()));
	let (bytes, text) = scratch.parts_mut();
	println!("parts mut {:?} {}", bytes.unwrap(), text.unwrap());
	let mut blank = api::Scratch::new("");
	let (bytes, text) = blank.parts_mut();
	println!("blank mut {} {}", bytes.is_none(), text.is_none());
}
