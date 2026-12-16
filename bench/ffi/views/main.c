// Fixed, trusted benchmark inputs only. Never expose these adapters as a module.
#include <Python.h>
#include "views.h"
#include "hooks.h"
#include <time.h>

enum shape { TEXT, BYTES, RECORD, WORDS, PAIRS };
enum mode { PLAIN, VIEW, STRICT, FORWARD };
static const char *shapes[] = {"text", "bytes", "record", "words", "pairs"};
static const char *modes[] = {"plain", "view", "strict", "forward"};

enum { N = 32 };
typedef union {
	std_buf buf;
	views_Pair record;
	views_vec_u32 words;
	views_vec_Pair pairs;
} Input;

typedef struct {
	std_buf owner;
	union {
		std_str_ref text;
		std_bytes_ref bytes;
		views_Pair_ref record;
		views_slice_u32_ref words;
		views_slice_Pair_ref pairs;
	};
} Loan;

static Loan lend(enum shape s, Input in) {
	Loan r = {0};
	switch (s) {
	case TEXT:
		r.owner = views_buf_copy(in.buf);
		r.text = views_str_as_ref(r.owner);
		break;
	case BYTES:
		r.owner = views_buf_copy(in.buf);
		r.bytes = views_buf_as_ref(r.owner);
		break;
	case RECORD: r.record = views_Pair_as_ref(in.record); break;
	case WORDS: r.words = views_slice_u32_as_ref(in.words); break;
	case PAIRS: r.pairs = views_slice_Pair_as_ref(in.pairs); break;
	}
	return r;
}

static void release(enum shape s, Loan r) {
	switch (s) {
	case TEXT:
	case BYTES: views_buf_free(r.owner); break;
	case RECORD: views_Pair_ref_free(r.record); break;
	case WORDS: views_slice_u32_ref_free(r.words); break;
	case PAIRS: views_slice_Pair_ref_free(r.pairs); break;
	}
}

static uint32_t plain(enum shape s, Input in) {
	switch (s) {
	case TEXT: return views_text(in.buf);
	case BYTES: return views_bytes_(in.buf);
	case RECORD: return views_record(in.record);
	case WORDS: return views_words(in.words);
	case PAIRS: return views_pairs(in.pairs);
	}
	abort();
}

static uint32_t checked(enum shape s, Loan r) {
	std_status status = 0;
	uint32_t v;
	switch (s) {
	case TEXT: v = views_text_ref(r.text, &status); break;
	case BYTES: v = views_bytes_ref(r.bytes, &status); break;
	case RECORD: v = views_record_ref(r.record, &status); break;
	case WORDS: v = views_words_ref(r.words, &status); break;
	case PAIRS: v = views_pairs_ref(r.pairs, &status); break;
	default: abort();
	}
	if (status) abort();
	return v;
}

// A stack argument, never a std_ref. Keep both arms live across optimization.
typedef struct {
	enum { TEMPORARY, CHECKED } kind;
	union { Input input; Loan loan; };
} Argument;

__attribute__((noipa)) static uint32_t dispatch(enum shape s, Argument a) {
	return a.kind == TEMPORARY ? plain(s, a.input) : checked(s, a.loan);
}

static uint32_t call(enum shape s, enum mode m, Input in, Loan r) {
	switch (m) {
	case PLAIN: return plain(s, in);
	case STRICT: return checked(s, r);
	case VIEW: return dispatch(s, (Argument){.kind = TEMPORARY, .input = in});
	case FORWARD: return dispatch(s, (Argument){.kind = CHECKED, .loan = r});
	}
	abort();
}

typedef struct {
	uint32_t words[N];
	views_Pair pairs[N];
} Storage;

static views_Pair pair(PyObject *p) {
	return (views_Pair){PyLong_AsUnsignedLong(PyTuple_GET_ITEM(p, 0)),
		PyLong_AsUnsignedLong(PyTuple_GET_ITEM(p, 1))};
}

// The caller holds immutable objects across GIL release. Materialize Python
// sequences in scratch storage for the duration of one conversion or call.
static Input convert(enum shape s, PyObject *obj, Storage *tmp) {
	switch (s) {
	case TEXT: {
		Py_ssize_t len;
		const char *p = PyUnicode_AsUTF8AndSize(obj, &len);
		if (!p) abort();
		return (Input){.buf = {.ptr = (const uint8_t *)p, .len = len}};
	}
	case BYTES:
		return (Input){.buf = {.ptr = (const uint8_t *)PyBytes_AS_STRING(obj), .len = PyBytes_GET_SIZE(obj)}};
	case RECORD: return (Input){.record = pair(obj)};
	case WORDS:
		for (int i = 0; i < N; i++) tmp->words[i] = PyLong_AsUnsignedLong(PyTuple_GET_ITEM(obj, i));
		return (Input){.words = {.ptr = tmp->words, .len = N}};
	case PAIRS:
		for (int i = 0; i < N; i++) tmp->pairs[i] = pair(PyTuple_GET_ITEM(obj, i));
		return (Input){.pairs = {.ptr = tmp->pairs, .len = N}};
	}
	abort();
}

// One synchronous case at a time, no callbacks or other Python threads.
static enum shape shape;
static enum mode mode;

static void drop_capsule(PyObject *obj) {
	Loan *r = PyCapsule_GetPointer(obj, "loan");
	release(shape, *r);
	free(r);
}

static PyObject *as_ref(PyObject *self, PyObject *obj) {
	(void)self;
	Storage tmp;
	Loan *r = malloc(sizeof *r);
	if (!r) abort();
	*r = lend(shape, convert(shape, obj, &tmp));
	return PyCapsule_New(r, "loan", drop_capsule);
}

static PyObject *read_value(PyObject *self, PyObject *obj) {
	(void)self;
	Storage tmp;
	Input in = {0};
	Loan r = {0};
	enum mode m = mode == FORWARD ? VIEW : mode;
	if (m == VIEW && PyCapsule_CheckExact(obj)) m = FORWARD;
	if (m == FORWARD || m == STRICT) r = *(Loan *)PyCapsule_GetPointer(obj, "loan");
	else in = convert(shape, obj, &tmp);
	uint32_t result;
	Py_BEGIN_ALLOW_THREADS
	result = call(shape, m, in, r);
	Py_END_ALLOW_THREADS
	return PyLong_FromUnsignedLong(result);
}

static PyObject *make, *read_one;
static const uint32_t expected[] = {97, 98, 99, 100, 101};

static void batch(Input in, PyObject *obj, int reuse) {
	bool owned = mode == STRICT || mode == FORWARD;
	if (obj) {
		PyObject *arg = owned ? PyObject_CallOneArg(make, obj) : obj;
		if (!arg) abort();
		for (int i = 0; i < reuse; i++) {
			PyObject *v = PyObject_CallOneArg(read_one, arg);
			if (!v || PyLong_AsLong(v) != expected[shape]) abort();
			Py_DECREF(v);
		}
		if (owned) Py_DECREF(arg);
	} else {
		Loan r = {0};
		if (owned) r = lend(shape, in);
		for (int i = 0; i < reuse; i++)
			if (call(shape, mode, in, r) != expected[shape]) abort();
		if (owned) release(shape, r);
	}
}

#ifdef ALLOCATIONS
// Separate glibc run so instrumentation affects neither timing nor Callgrind.
extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);
static volatile size_t allocations;
void *malloc(size_t n) { allocations++; return __libc_malloc(n); }
void *calloc(size_t n, size_t size) { allocations++; return __libc_calloc(n, size); }
void *realloc(void *p, size_t n) { allocations++; return __libc_realloc(p, n); }
#else
static uint64_t ns(clockid_t clock) {
	struct timespec t;
	if (clock_gettime(clock, &t)) abort();
	return t.tv_sec * 1000000000ULL + t.tv_nsec;
}
#endif

static void measure(Input in, PyObject *obj, int reuse, bool counting) {
	char name[80];
	snprintf(name, sizeof name, "%s-%s-%d", shapes[shape], modes[mode], reuse);
	for (int i = 0; i < 128; i++) batch(in, obj, reuse);
#ifdef ALLOCATIONS
	(void)counting;
	size_t before = allocations;
	for (int i = 0; i < 1024; i++) batch(in, obj, reuse);
	printf("%s %.4f\n", name, (allocations - before) / 1024.);
#else
	int calls = counting ? 1024 : 262144;
	uint64_t wall = ns(CLOCK_MONOTONIC), cpu = ns(CLOCK_THREAD_CPUTIME_ID);
	hooks_start();
	for (int i = 0; i < calls / reuse; i++) batch(in, obj, reuse);
	hooks_stop(name);
	cpu = ns(CLOCK_THREAD_CPUTIME_ID) - cpu;
	wall = ns(CLOCK_MONOTONIC) - wall;
	if (!counting) printf("%s %.2f %.2f\n", name, (double)wall / calls, (double)cpu / calls);
#endif
}

int main(int argc, char **argv) {
	if (argc != 2 || (strcmp(argv[1], "python") && strcmp(argv[1], "c"))) return 1;
	bool python = !strcmp(argv[1], "python");
	bool counting = hooks_init(python ? "bench/ffi/views/main.c::python" : "bench/ffi/views/main.c::c");
	char data[256], bytes[256];
	memset(bytes, 'b', sizeof bytes);
	memset(data, 'a', sizeof data);
	Storage storage;
	for (int i = 0; i < N; i++) {
		storage.words[i] = 100;
		storage.pairs[i] = (views_Pair){42, 59};
	}
	Input buf = {.buf = {.ptr = (uint8_t *)data, .len = sizeof data}};
	Input inputs[] = {buf, {.buf = {.ptr = (uint8_t *)bytes, .len = sizeof bytes}},
		{.record = {42, 57}}, {.words = {.ptr = storage.words, .len = N}},
		{.pairs = {.ptr = storage.pairs, .len = N}}};
	PyObject *objects[5] = {0};
	if (python) {
		Py_Initialize();
		static PyMethodDef create = {"as_ref", as_ref, METH_O, NULL};
		static PyMethodDef read = {"read", read_value, METH_O, NULL};
		make = PyCFunction_New(&create, NULL);
		read_one = PyCFunction_New(&read, NULL);
		objects[TEXT] = PyUnicode_FromStringAndSize(data, sizeof data);
		objects[BYTES] = PyBytes_FromStringAndSize(bytes, sizeof bytes);
		objects[RECORD] = Py_BuildValue("(ii)", 42, 57);
		objects[WORDS] = PyTuple_New(N);
		objects[PAIRS] = PyTuple_New(N);
		for (int i = 0; i < N; i++) {
			PyTuple_SET_ITEM(objects[WORDS], i, PyLong_FromLong(100));
			PyTuple_SET_ITEM(objects[PAIRS], i, Py_BuildValue("(ii)", 42, 59));
		}
	}
	for (shape = TEXT; shape <= PAIRS; shape++) {
		for (enum mode path = PLAIN; path <= FORWARD; path++) {
			mode = path;
			measure(inputs[shape], objects[shape], 1, counting);
			measure(inputs[shape], objects[shape], 32, counting);
		}
		Py_XDECREF(objects[shape]);
	}
	if (python) {
		Py_DECREF(make);
		Py_DECREF(read_one);
		Py_Finalize();
	}
}
