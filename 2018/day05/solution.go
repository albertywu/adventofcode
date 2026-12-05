// Stack-based reaction (adjacent same letter, opposite case). Part 2: try removing each letter type.
package main

import (
	"fmt"
	"os"
	"strings"
)

func react(s string, skip byte) int {
	st := make([]byte, 0, len(s))
	for i := 0; i < len(s); i++ {
		c := s[i]
		if skip != 0 && c|0x20 == skip {
			continue
		}
		if n := len(st); n > 0 && st[n-1] != c && st[n-1]|0x20 == c|0x20 {
			st = st[:n-1]
		} else {
			st = append(st, c)
		}
	}
	return len(st)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(data))
	fmt.Println(react(s, 0))
	best := len(s)
	for t := byte('a'); t <= 'z'; t++ {
		if n := react(s, t); n < best {
			best = n
		}
	}
	fmt.Println(best)
}
