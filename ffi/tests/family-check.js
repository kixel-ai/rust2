// What `family-default.js` and `family-mixed.js` share: the size of each module `load()`
// compiled, which tells the full one from the default one, and their checks. Imported first,
// it wraps WebAssembly's compilers before any load.

const compiled = [];
const compile = WebAssembly.compile;
WebAssembly.compile = (bytes) => {
	compiled.push(bytes.byteLength);
	return compile(bytes);
};
const compileStreaming = WebAssembly.compileStreaming;
WebAssembly.compileStreaming = async (source) => {
	const response = await source;
	compiled.push((await response.clone().arrayBuffer()).byteLength);
	return compileStreaming(response);
};

/** The size of each module compiled so far, in order. */
export function sizes() {
	return compiled.join(",");
}

export function check(ok, what) {
	if (!ok) throw new Error(`failed: ${what}`);
}

/** What `f` threw, or `returned`. */
export function thrown(f) {
	try {
		f();
		return "returned";
	} catch (error) {
		return String(error);
	}
}
