use super::*;

#[test]
fn wasi_lists_only_host_methods() {
	assert!(wasi().contains(&"fd_write"));
	assert!(!wasi().contains(&"path_open"));
	assert!(!wasi().contains(&"load"));
}

#[test]
fn host_lists_each_module_and_its_functions() {
	let imports = host_imports();
	assert_eq!(
		imports["rust2-web/handle@1"],
		[
			"handle_clone",
			"handle_clone_object",
			"handle_close_on_unload",
			"handle_drop",
			"handle_close",
			"handle_is"
		]
	);
	assert_eq!(
		imports["rust2-web/promise@1"],
		["promise_watch", "promise_poll", "promise_cancel"]
	);
	assert_eq!(
		imports["rust2-web/streams@1"],
		[
			"stream_reader",
			"reader_read",
			"read_result",
			"reader_closed",
			"reader_cancel",
			"bytes_len",
			"bytes_copy",
			"stream_writer",
			"writer_ready",
			"writer_write",
			"writer_write_value",
			"writer_close",
			"writer_closed",
			"writer_abort",
			"writer_release",
			"error_info"
		]
	);
	assert_eq!(
		imports["rust2-web/message@1"],
		[
			"message_post",
			"message_listen",
			"message_poll",
			"message_read",
			"message_scope",
			"buffer_new",
			"buffer_len",
			"buffer_read"
		]
	);
	assert_eq!(
		imports["rust2-web/codecs@1"],
		[
			"codec_new",
			"codec_supported",
			"codec_configure",
			"codec_decode",
			"codec_encode",
			"codec_flush",
			"codec_reset",
			"codec_state",
			"codec_queue_size",
			"codec_dequeue",
			"codec_ready",
			"codec_take",
			"codec_close",
			"codec_detach",
			"chunk_new",
			"chunk_info",
			"chunk_copy",
			"frame_new",
			"frame_info",
			"frame_allocation",
			"frame_copy",
			"copied",
			"data_new",
			"data_info",
			"data_allocation",
			"data_copy",
			"error_info",
			"bytes_length",
			"bytes_copy"
		]
	);
	assert_eq!(
		imports["rust2-web/webtransport@1"],
		[
			"webtransport_new",
			"webtransport_ready",
			"webtransport_closed",
			"webtransport_close_info",
			"webtransport_protocol",
			"webtransport_incoming",
			"webtransport_datagrams",
			"webtransport_send_datagram",
			"webtransport_max_datagram_size",
			"webtransport_open",
			"webtransport_bidi",
			"webtransport_close",
			"webtransport_stats",
			"webtransport_stats_read",
			"webtransport_stream_error",
			"webtransport_send_order",
			"webtransport_aborted"
		]
	);
	assert_eq!(
		imports["rust2-web/websocket@1"],
		[
			"websocket_new",
			"websocket_opened",
			"websocket_messages",
			"websocket_protocol",
			"websocket_text",
			"websocket_send",
			"websocket_drained",
			"websocket_close",
			"websocket_closed",
			"websocket_close_info"
		]
	);
	assert_eq!(imports["rust2-web/fetch@1"], ["fetch_start", "fetch_read"]);
	// host.ts's own `imports` names every module it holds, as the binding's does.
	let tail = &HOST[HOST.rfind("export const imports").unwrap()..];
	for name in imports.keys() {
		assert!(tail.contains(&format!("\"{name}\": ")), "host.ts's imports lack {name}");
	}
}

#[test]
fn host_finds_the_object_its_imports_name() {
	let host = "import * as rt from \"./rt.ts\";\n\n// #region host x/y@1\nconst shared = {\n\thelper(): void {},\n};\nconst module = {\n\tcall(): void {},\n};\n// #endregion host x/y@1\n\n/** imports */\nexport const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {\n\t\"x/y@1\": module,\n};\n";
	let (_, modules) = parse_host(host);
	assert_eq!(modules.len(), 1);
	assert_eq!(modules[0].object, "module");
	assert_eq!(modules[0].functions, ["call"]);
}

#[test]
fn host_carries_only_the_modules_reached() {
	let file = |files: &[(String, String)], name: &str| {
		files
			.iter()
			.find(|(n, _)| n == name)
			.map(|(_, text)| text.clone())
			.unwrap()
	};
	let none = host(&Default::default()).unwrap();
	let ts = file(&none, "host.ts");
	assert!(!ts.contains("#region") && !ts.contains("from \"./rt.ts\""), "{ts}");
	assert!(file(&none, "host.js").contains("export const imports = {}"));
	let handle = host(&["rust2-web/handle@1".to_string()].into()).unwrap();
	let ts = file(&handle, "host.ts");
	assert!(ts.contains("handle_clone(") && !ts.contains("promise_watch("), "{ts}");
	let js = file(&handle, "host.js");
	assert!(
		js.contains("\"rust2-web/handle@1\": handle") && !js.contains("promise"),
		"{js}"
	);
	assert!(host(&["rust2-web/absent@1".to_string()].into()).is_err());
}

#[test]
fn host_of_every_module_compiles() {
	// A module may reach every host module at once, whose regions share one scope.
	let all = host_imports().keys().map(|name| name.to_string()).collect();
	if let Err(e) = host(&all) {
		panic!("host.ts of every host module: {e}");
	}
}

/// A field or parameter named as a namespace imports nothing; a member read imports it.
#[test]
fn imports_follow_member_reads() {
	use super::emit::module_imports;
	use rust2_js::uses;
	assert_eq!(
		module_imports("type Rgb = { r: number; g: number };\nfunction f(rt: number) {}"),
		""
	);
	assert_eq!(
		module_imports("return g.f(rt.alloc(4, 4));"),
		"import * as rt from \"./rt.ts\";\nimport * as g from \"./glue.ts\";\n"
	);
	assert!(!uses("x.rt.y", "rt."));
	assert_eq!(
		module_imports("let v: std.u64 = 0;"),
		"import * as std from \"@rust2/std\";\n"
	);
}
