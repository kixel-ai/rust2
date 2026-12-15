use super::*;

fn location(lo: u32) -> Location {
	Location {
		root: Some(0),
		file: "src/lib.rs".into(),
		lo,
		hi: lo + 1,
		len: 10,
	}
}

/// A read span equals another at its location, a fresh one only itself, and each writes
/// its location, as api.json has always spelled it.
#[test]
fn spans_compare_and_round_trip() {
	assert_eq!(SourceSpan::at(location(1)), SourceSpan::at(location(1)));
	assert_ne!(SourceSpan::at(location(1)), SourceSpan::at(location(2)));
	let fresh = SourceSpan::fresh(Some(location(1)));
	assert_ne!(fresh, SourceSpan::at(location(1)));
	assert!(!SourceSpan::fresh(None).is_dummy() && SourceSpan::DUMMY.is_dummy());

	let json = serde_json::to_string(&fresh).unwrap();
	assert_eq!(json, r#"{"root":0,"file":"src/lib.rs","lo":1,"hi":2,"len":10}"#);
	assert_eq!(
		serde_json::from_str::<SourceSpan>(&json).unwrap(),
		SourceSpan::at(location(1))
	);
	assert_eq!(serde_json::to_string(&SourceSpan::fresh(None)).unwrap(), "null");
	assert_eq!(blank(|| serde_json::to_string(&fresh).unwrap()), "null");
	assert!(serde_json::from_str::<SourceSpan>("null").unwrap().is_dummy());
}

#[test]
fn session_preserves_expansion_and_absent_locations() {
	let spans = [
		SourceSpan::fresh(Some(location(1))),
		SourceSpan::fresh(Some(location(1))),
		SourceSpan::fresh(None),
		SourceSpan::fresh(None),
		SourceSpan::DUMMY,
	];
	let send = session(Session::Compiler, || serde_json::to_string(&spans).unwrap());
	let reply = session(Session::generator(), || {
		let received: [SourceSpan; 5] = serde_json::from_str(&send).unwrap();
		assert_eq!(received.iter().collect::<std::collections::HashSet<_>>().len(), 5);
		assert!(received[4].is_dummy());
		assert!(received.iter().all(|span| span.location().is_none()));
		assert_eq!(
			blank(|| serde_json::to_string(&received).unwrap()),
			"[null,null,null,null,null]"
		);
		assert_eq!(
			serde_json::from_str::<SourceSpan>(&spans[0].0.to_string()).unwrap(),
			received[0]
		);
		serde_json::to_string(&received).unwrap()
	});
	assert_eq!(send, reply);
	assert_eq!(
		session(Session::Compiler, || serde_json::from_str::<[SourceSpan; 5]>(&reply)
			.unwrap()),
		spans
	);
	assert!(serde_json::from_str::<SourceSpan>("1").is_err());
}
