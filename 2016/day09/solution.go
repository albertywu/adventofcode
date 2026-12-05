// Decompressed length without expanding: v1 skips marker data, v2 recurses into repeated data.
package main

import (
	"fmt"
	"os"
	"strings"
)

func length(s string, recurse bool) int64 {
	var n int64
	for i := 0; i < len(s); {
		if s[i] == '(' {
			var ln, rep, used int
			end := strings.IndexByte(s[i:], ')')
			fmt.Sscanf(s[i:i+end+1], "(%dx%d)", &ln, &rep)
			used = end + 1
			i += used
			if recurse {
				n += int64(rep) * length(s[i:i+ln], true)
			} else {
				n += int64(rep * ln)
			}
			i += ln
		} else {
			n++
			i++
		}
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	s := strings.Join(strings.Fields(string(data)), "")
	fmt.Println(length(s, false))
	fmt.Println(length(s, true))
}
