// Hex grid with axial coords; distance = (|q|+|r|+|q+r|)/2. p1 = final distance, p2 = max distance along the path.
package main

import (
	"fmt"
	"os"
	"strings"
)

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	d := map[string][2]int{"n": {0, -1}, "s": {0, 1}, "ne": {1, -1}, "sw": {-1, 1}, "nw": {-1, 0}, "se": {1, 0}}
	q, r, best := 0, 0, 0
	dist := func() int { return (abs(q) + abs(r) + abs(q+r)) / 2 }
	for _, step := range strings.Split(strings.TrimSpace(string(data)), ",") {
		v := d[strings.TrimSpace(step)]
		q += v[0]
		r += v[1]
		best = max(best, dist())
	}
	fmt.Println(dist())
	fmt.Println(best)
}
