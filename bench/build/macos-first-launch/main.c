// A fresh executable: UNIQ makes each build's bytes, and so its cdhash, unique.
#ifdef WARM
extern int warm_fn(int);
#endif

static volatile const char uniq[] = UNIQ;

int main(void) {
	(void)uniq[0];
#ifdef WARM
	return warm_fn(1) == 3 ? 0 : 1;
#else
	return 0;
#endif
}
