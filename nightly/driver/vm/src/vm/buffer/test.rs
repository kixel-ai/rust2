use super::*;

fn setup(size: usize) -> (Program, Address) {
	let mut arena = Arena::new();
	let slots = (0..size)
		.map(|i| arena.alloc(Some(Value::Bits((i as u8).into()))))
		.collect();
	let owner = arena.alloc(Some(Value::Buffer(Buffer { slots, start: 0 })));
	let vm = Program {
		output: None,
		graph: vec![],
		entries: vec![],
		drops: vec![DropPlan {
			destructor: None,
			fields: vec![],
			element: Some(None),
		}],
		targets: vec![],
		methods: vec![],
		arena,
		spans: vec![],
		span: 0,
		panic_message: None,
		unwinding: 0,
		frames: vec![],
	};
	(vm, owner)
}

fn buffer(vm: &Program, owner: Address) -> &Buffer {
	let Value::Buffer(buf) = vm.arena.read(owner).unwrap() else {
		panic!()
	};
	buf
}

#[test]
fn invalidation_and_bounds() {
	let (mut vm, owner) = setup(8);
	for (op, n) in [(Op::Advance, 1), (Op::Split, 0), (Op::Advance, 0), (Op::Truncate, 7)] {
		let view = vm.view(&Value::Ref(owner)).unwrap();
		let result = vm.buffer_op(op, vec![Value::Ref(owner), Value::Bits(n)]).unwrap();
		vm.arena.discard(result).unwrap();
		assert!(matches!(vm.elements(view), Err(Failure::Trap(Trap::StaleSlice))));
	}
	let mut dead = vm.view(&Value::Ref(owner)).unwrap();
	dead.start = 0;
	assert!(matches!(vm.elements(dead), Err(Failure::Trap(Trap::InvalidAssumption))));
	for op in [Op::Split, Op::Advance] {
		let result = vm.buffer_op(op, vec![Value::Ref(owner), Value::Bits(8)]);
		assert!(matches!(result, Err(Failure::Panic)));
		assert_eq!(vm.bytes(&Value::Ref(owner)).unwrap(), [1, 2, 3, 4, 5, 6, 7]);
	}
}

#[test]
fn each_byte_has_one_owner() {
	for plan in [None, Some(0)] {
		let (mut vm, owner) = setup(12);
		let original = buffer(&vm, owner).live().to_vec();
		let prefix = vm
			.buffer_op(Op::Split, vec![Value::Ref(owner), Value::Bits(2)])
			.unwrap();
		vm.buffer_op(Op::Advance, vec![Value::Ref(owner), Value::Bits(1)])
			.unwrap();
		vm.buffer_op(Op::Push, vec![Value::Ref(owner), Value::Bits(42)])
			.unwrap();
		let reused = *buffer(&vm, owner).live().last().unwrap();
		assert!(matches!(vm.arena.read(original[2]), Err(Trap::DanglingRef)));
		vm.buffer_op(Op::Truncate, vec![Value::Ref(owner), Value::Bits(4)])
			.unwrap();
		assert!(matches!(vm.arena.read(reused), Err(Trap::DanglingRef)));
		assert_eq!(buffer(&vm, owner).live(), &original[3..7]);
		vm.drop_slot(owner, plan).unwrap();
		for &at in &original[2..] {
			assert!(matches!(vm.arena.read(at), Err(Trap::DanglingRef)));
		}
		let other = vm.arena.alloc(Some(prefix));
		assert_eq!(vm.bytes(&Value::Ref(other)).unwrap(), [0, 1]);
		vm.drop_slot(other, plan).unwrap();
		for &at in &original[..2] {
			assert!(matches!(vm.arena.read(at), Err(Trap::DanglingRef)));
		}
	}
}

#[test]
fn one_byte_reads_move_at_most_one_unread_window() {
	for (size, reads) in [(4096, 4096), (16384, 16384), (65536, 65536), (4096, 65536)] {
		let sliding = reads > size;
		let (mut vm, owner) = setup(size);
		let mut moved = 0;
		let mut peak = size;
		for i in 0..reads {
			let start = buffer(&vm, owner).start;
			let op = if !sliding && i % 3 == 0 { Op::Advance } else { Op::Split };
			let head = vm.buffer_op(op, vec![Value::Ref(owner), Value::Bits(1)]).unwrap();
			vm.arena.discard(head).unwrap();
			let after = buffer(&vm, owner);
			let live = after.live().len();
			assert_eq!(live, if sliding { size - 1 } else { size - i - 1 });
			// Count address shifts, independent of allocator moves during shrink.
			if after.start != start + 1 {
				moved += live;
			}
			peak = peak.max(after.slots.capacity());
			assert!(after.slots.capacity() <= 4 * live.max(16));
			if sliding {
				vm.buffer_op(Op::Push, vec![Value::Ref(owner), Value::Bits(0)]).unwrap();
			}
		}
		eprintln!("{size} bytes, {reads} reads: {moved} unread addresses moved, peak {peak} slots");
		assert!(moved <= reads, "{moved} unread addresses moved for {reads} reads");
	}
}
