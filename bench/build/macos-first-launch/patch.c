// A fresh patch dylib, linked against the warm library's exported symbols.
extern int warm_fn(int);

static volatile const char uniq[] = UNIQ;

int patch_fn(int x) {
	(void)uniq[0];
	return warm_fn(x);
}
