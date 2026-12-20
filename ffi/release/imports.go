// Rewrite only the check's local binding imports, leaving transcript strings intact.
package main

import (
	"bytes"
	"go/format"
	"go/parser"
	"go/token"
	"os"
	"strconv"
	"strings"
)

func main() {
	from, to := os.Args[1]+"/", os.Args[2]+"/"
	for _, path := range os.Args[3:] {
		set := token.NewFileSet()
		file, err := parser.ParseFile(set, path, nil, parser.ParseComments)
		if err != nil {
			panic(err)
		}
		for _, spec := range file.Imports {
			name, err := strconv.Unquote(spec.Path.Value)
			if err != nil {
				panic(err)
			}
			if suffix, ok := strings.CutPrefix(name, from); ok {
				spec.Path.Value = strconv.Quote(to + suffix)
			}
		}
		var buf bytes.Buffer
		if err := format.Node(&buf, set, file); err != nil {
			panic(err)
		}
		if err := os.WriteFile(path, buf.Bytes(), 0644); err != nil {
			panic(err)
		}
	}
}
