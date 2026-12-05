// Walk the turns on a grid; part 2 records every visited block and stops at the first repeat.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	toks := strings.Fields(strings.ReplaceAll(string(data), ",", " "))
	x, y, dx, dy := 0, 0, 0, 1
	second := -1
	seen := map[[2]int]bool{{0, 0}: true}
	for _, t := range toks {
		if t[0] == 'L' {
			dx, dy = -dy, dx
		} else {
			dx, dy = dy, -dx
		}
		n, _ := strconv.Atoi(t[1:])
		for i := 0; i < n; i++ {
			x += dx
			y += dy
			if second < 0 {
				if seen[[2]int{x, y}] {
					second = abs(x) + abs(y)
				}
				seen[[2]int{x, y}] = true
			}
		}
	}
	fmt.Println(abs(x) + abs(y))
	fmt.Println(second)
}
