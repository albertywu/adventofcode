// Single-pass state machine. Part 1: sum of group depths; part 2: non-cancelled characters inside garbage.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(data))
	depth, score, garbage := 0, 0, 0
	inGarbage, skip := false, false
	for i := 0; i < len(s); i++ {
		ch := s[i]
		switch {
		case skip:
			skip = false
		case ch == '!':
			skip = true
		case inGarbage:
			if ch == '>' {
				inGarbage = false
			} else {
				garbage++
			}
		case ch == '<':
			inGarbage = true
		case ch == '{':
			depth++
			score += depth
		case ch == '}':
			depth--
		}
	}
	fmt.Println(score)
	fmt.Println(garbage)
}
