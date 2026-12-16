use super::{dispatch, mpsc};

#[test]
fn token_goes_to_the_longest_chain_ready_at_release() {
	let (requests, pending) = mpsc::channel();
	let (leaf, last) = mpsc::channel();
	let (chain, first) = mpsc::channel();
	requests.send((0, leaf)).unwrap();
	let mut arriving = Some((requests, chain));
	let mut token = 0;
	dispatch(pending, &[0, 3], || {
		if let Some((requests, chain)) = arriving.take() {
			requests.send((1, chain)).unwrap();
		}
		token += 1;
		token
	});
	assert_eq!(first.recv().unwrap(), 1);
	assert_eq!(last.recv().unwrap(), 2);
}
