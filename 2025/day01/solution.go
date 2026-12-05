// Simulate the dial mod 100; part 1 counts rests at 0, part 2 counts every click that hits 0.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	pos, p1, p2 := 50, 0, 0
	for _, line := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(line[1:])
		right := line[0] == 'R'
		first := pos
		if right {
			first = (100 - pos) % 100
		}
		if first == 0 {
			first = 100
		}
		if n >= first {
			p2 += 1 + (n-first)/100
		}
		if right {
			pos = (pos + n) % 100
		} else {
			pos = ((pos-n)%100 + 100) % 100
		}
		if pos == 0 {
			p1++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
