// Day 1: track floor with +1/-1 per paren; part 2 = first index where floor hits -1.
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
	b, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(b))
	floor, first := 0, 0
	for i, c := range s {
		if c == '(' {
			floor++
		} else {
			floor--
		}
		if floor == -1 && first == 0 {
			first = i + 1
		}
	}
	fmt.Println(floor)
	fmt.Println(first)
}
