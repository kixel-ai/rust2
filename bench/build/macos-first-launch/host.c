// Warm test host: stays resident and, per stdin line, fork()s a child that runs
// one request, printing "wall_ms child_cpu_ms" per line.
//   none           child exits at once (the fork floor)
//   dlopen <path>  child dlopens <path> and checks its patch_fn against warm_fn
// The parent never starts a thread, so fork() without exec is safe.
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

extern int warm_fn(int);

static void child(const char *mode, const char *path) {
	if (strcmp(mode, "none") == 0)
		_exit(0);
	if (strcmp(mode, "dlopen") != 0 || path == NULL)
		_exit(10);
	void *h = dlopen(path, RTLD_NOW | RTLD_LOCAL);
	if (h == NULL) {
		fprintf(stderr, "dlopen: %s\n", dlerror());
		_exit(11);
	}
	int (*patch_fn)(int) = (int (*)(int))dlsym(h, "patch_fn");
	if (patch_fn == NULL)
		_exit(12);
	_exit(patch_fn(1) == warm_fn(1) ? 0 : 13);
}

int main(void) {
	char line[4096];
	setvbuf(stdout, NULL, _IOLBF, 0);
	if (warm_fn(1) != 3)
		return 1;
	while (fgets(line, sizeof line, stdin) != NULL) {
		line[strcspn(line, "\n")] = 0;
		char *path = strchr(line, ' ');
		if (path != NULL)
			*path++ = 0;
		struct timespec a, b;
		clock_gettime(CLOCK_MONOTONIC, &a);
		pid_t pid = fork();
		if (pid < 0) {
			perror("fork");
			return 1;
		}
		if (pid == 0)
			child(line, path);
		int status;
		struct rusage ru;
		if (wait4(pid, &status, 0, &ru) < 0) {
			perror("wait4");
			return 1;
		}
		clock_gettime(CLOCK_MONOTONIC, &b);
		if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) {
			fprintf(stderr, "child %s %s: status %d\n", line, path ? path : "", status);
			printf("error\n");
			continue;
		}
		double wall = (b.tv_sec - a.tv_sec) * 1e3 + (b.tv_nsec - a.tv_nsec) / 1e6;
		double cpu = (ru.ru_utime.tv_sec + ru.ru_stime.tv_sec) * 1e3 + (ru.ru_utime.tv_usec + ru.ru_stime.tv_usec) / 1e3;
		printf("%.2f %.2f\n", wall, cpu);
	}
	return 0;
}
