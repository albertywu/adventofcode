// Day 5: boarding pass is a 10-bit binary number (B/R = 1); part 2 is the one missing id between min and max.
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
	ids := map[int]bool{}
	mn, mx := 1<<30, 0
	for _, l := range strings.Fields(string(data)) {
		id := 0
		for _, c := range l {
			id <<= 1
			if c == 'B' || c == 'R' {
				id |= 1
			}
		}
		ids[id] = true
		mn, mx = min(mn, id), max(mx, id)
	}
	fmt.Println(mx)
	for i := mn; i < mx; i++ {
		if !ids[i] {
			fmt.Println(i)
			break
		}
	}
}
