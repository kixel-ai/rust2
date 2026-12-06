//go:build !windows

package main

import "api/api"

// stray checks that a path that is no UTF-8 is a Go string all the same: Unix and WASI have
// it, so the tests' export serves it without an error, and the builder's, which holds
// Windows, with one.
func stray() {
	check(api.Stray() == "\xff", "a path that is not UTF-8 crosses as its bytes")
	var lent string
	api.VisitStray(func(path string) { lent = path })
	check(lent == "\xff", "a path Rust lends that is not UTF-8 crosses as its bytes")
}
