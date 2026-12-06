package main

import (
	"errors"

	"api/api"
)

// stray checks that a path that is no UTF-8, which Windows lacks, is unsupported on its
// library: the tests' export holds it for wasm32.
func stray() {
	_, err := api.Stray()
	check(errors.Is(err, errors.ErrUnsupported), "a path that is not UTF-8 is unsupported on Windows")
	err = api.VisitStray(func(string) { panic("Rust lent a path Windows lacks") })
	check(errors.Is(err, errors.ErrUnsupported), "a path Rust lends that is not UTF-8 is unsupported on Windows")
}
