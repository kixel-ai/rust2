/* The POSIX threads the C tests and moq/moq.c use: <pthread.h>, or on Windows, whose C
 * runtime has none, the same calls over its own threads, slim locks, and condition
 * variables, with the realtime clock a deadline is on. */

#ifndef RUST2_TESTS_THREAD_H
#define RUST2_TESTS_THREAD_H

#ifndef _WIN32
#include <pthread.h>
#else
#include <errno.h>
#include <stdlib.h>
#include <time.h>

#define WIN32_LEAN_AND_MEAN
#include <windows.h>

#define CLOCK_REALTIME 0

/* The realtime clock, C11's `TIME_UTC`; no other clock is used here. */
static inline int clock_gettime(int clock, struct timespec *now) {
	(void)clock;
	return timespec_get(now, TIME_UTC) == TIME_UTC ? 0 : -1;
}

typedef HANDLE pthread_t;
typedef SRWLOCK pthread_mutex_t;
typedef CONDITION_VARIABLE pthread_cond_t;

#define PTHREAD_MUTEX_INITIALIZER SRWLOCK_INIT
#define PTHREAD_COND_INITIALIZER CONDITION_VARIABLE_INIT

/* A thread's start routine and argument, which Windows' signature cannot carry. */
struct rust2_thread_start {
	void *(*start)(void *);
	void *arg;
};

static inline DWORD WINAPI rust2_thread_run(LPVOID data) {
	struct rust2_thread_start start = *(struct rust2_thread_start *)data;
	free(data);
	start.start(start.arg);
	return 0;
}

/* The attributes are always NULL here. */
static inline int pthread_create(pthread_t *thread, const void *attr, void *(*start)(void *), void *arg) {
	(void)attr;
	struct rust2_thread_start *data = malloc(sizeof *data);
	if (!data) return ENOMEM;
	data->start = start;
	data->arg = arg;
	*thread = CreateThread(NULL, 0, rust2_thread_run, data, 0, NULL);
	if (!*thread) {
		free(data);
		return EAGAIN;
	}
	return 0;
}

/* The result is always NULL here. */
static inline int pthread_join(pthread_t thread, void **result) {
	(void)result;
	if (WaitForSingleObject(thread, INFINITE) != WAIT_OBJECT_0) return EINVAL;
	CloseHandle(thread);
	return 0;
}

static inline int pthread_mutex_lock(pthread_mutex_t *mutex) {
	AcquireSRWLockExclusive(mutex);
	return 0;
}

static inline int pthread_mutex_unlock(pthread_mutex_t *mutex) {
	ReleaseSRWLockExclusive(mutex);
	return 0;
}

static inline int pthread_cond_wait(pthread_cond_t *cond, pthread_mutex_t *mutex) {
	return SleepConditionVariableSRW(cond, mutex, INFINITE, 0) ? 0 : EINVAL;
}

static inline int pthread_cond_timedwait(pthread_cond_t *cond, pthread_mutex_t *mutex, const struct timespec *deadline) {
	struct timespec now;
	clock_gettime(CLOCK_REALTIME, &now);
	long long ms = (long long)(deadline->tv_sec - now.tv_sec) * 1000 + (deadline->tv_nsec - now.tv_nsec) / 1000000;
	if (SleepConditionVariableSRW(cond, mutex, ms > 0 ? (DWORD)ms : 0, 0)) return 0;
	return GetLastError() == ERROR_TIMEOUT ? ETIMEDOUT : EINVAL;
}

static inline int pthread_cond_broadcast(pthread_cond_t *cond) {
	WakeAllConditionVariable(cond);
	return 0;
}
#endif

#endif
