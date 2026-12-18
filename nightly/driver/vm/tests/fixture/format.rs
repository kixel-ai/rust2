#[derive(Debug)]
struct Pair {
	lo: i8,
	hi: u16,
}

struct Message(u16);

impl std::fmt::Display for Message {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "id={:04}", self.0)
	}
}

#[test]
fn formatting() {
	let n = -3i8;
	let p = Pair { lo: n, hi: 42 };
	let msg = Message(p.hi);
	assert_eq!(
		format!("{n:>4} {n:x?} {msg} {msg}").as_bytes(),
		b"  -3 fd id=0042 id=0042"
	);
	assert_eq!(format!("{p:#?}").as_bytes(), b"Pair {\n    lo: -3,\n    hi: 42,\n}");
	assert_eq!(p.lo, n);
	assert_eq!(msg.to_string().as_bytes(), b"id=0042");
}

#[test]
fn strings() {
	let mut s = String::new();
	s.push_str("λ");
	assert_eq!(s, "λ");
	let mut copied = s.clone();
	copied.push_str("x");
	assert_eq!(s.as_str(), "λ");
	assert!(copied.len() == 3);
	assert_eq!(String::from("λx"), copied);
	assert_eq!(format!("{copied} {copied:?}"), "λx \"λx\"");
	assert_eq!("λx".to_string(), copied);
	let from_bytes = String::from_utf8(vec![52, 50]).unwrap();
	assert_eq!(from_bytes, 42u8.to_string().clone());
	assert_eq!(format!("{}", 42).len(), 2);
}

#[test]
fn owned_elements() {
	let strings = vec![String::from("a")];
	let mut copied = strings.clone();
	assert!(copied == strings);
	copied.extend_from_slice(&strings);
	copied[0].push_str("b");
	assert_eq!(strings[0], "a");
	assert_eq!(copied[0], "ab");
	assert_eq!(copied[1], "a");
}

#[test]
fn recursive() {
 #[derive(Debug)]
 struct Node(Vec<Node>);
 let tree = Node(vec![Node(vec![])]);
 assert_eq!(tree.0.len(),1);
 assert_eq!(format!("{tree:?}"),"Node([Node([])])");
}
