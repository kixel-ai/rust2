//go:build !windows

package main

import (
	"api/api"

	"rust2.kixel.ai/std/v2"
)

// stray checks that a path that is no UTF-8 is a std.Path all the same: Unix and WASI have
// it, so the tests' export serves it without an error, and the builder's, which holds
// Windows, with one.
func stray() {
	check(api.Stray().String() == "\xff", "a path that is not UTF-8 crosses as its bytes")
	var lent std.Path
	api.VisitStray(func(path std.Path) { lent = path })
	check(lent.String() == "\xff", "a path Rust lends that is not UTF-8 crosses as its bytes")
}
