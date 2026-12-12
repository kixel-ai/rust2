//! What C's `refs` case prints, natively: borrows each `_ref` function returns, used through
//! other `_ref` functions, as Rust's borrow checker accepts them.

use api::{Book, Shelf, first_over, thicker};

fn main() {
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
}
