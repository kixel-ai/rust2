//! A binary's crate exports nothing, but its spawns and async code still count. It depends
//! on a crate with violations, which stop none of its own.

fn main() {
	tokio::spawn(async {}); //~ unboxed_spawn async_code
	fixture::spawns();
}
