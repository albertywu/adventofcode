// Day 8: part 1 = code length minus decoded length; part 2 = re-encoded length minus code length.
package main

import (
	"fmt"
	"os"
	"strings"
)

func decodedLen(s string) int {
	body := s[1 : len(s)-1]
	i, n := 0, 0
	for i < len(body) {
		if body[i] == '\\' {
			if body[i+1] == 'x' {
				i += 4
			} else {
				i += 2
			}
		} else {
			i++
		}
		n++
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, s := range strings.Fields(string(b)) {
		p1 += len(s) - decodedLen(s)
		p2 += 2 + strings.Count(s, `"`) + strings.Count(s, `\`)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
