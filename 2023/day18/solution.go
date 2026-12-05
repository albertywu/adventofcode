// Day 18: area of the dug loop = shoelace area + half the perimeter + 1 (Pick's theorem). Part 2 decodes steps from the hex colour.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type step struct{ dx, dy, n int64 }

func area(steps []step) int64 {
	var x, y, twice, perim int64
	for _, s := range steps {
		nx, ny := x+s.dx*s.n, y+s.dy*s.n
		twice += x*ny - nx*y
		perim += s.n
		x, y = nx, ny
	}
	if twice < 0 {
		twice = -twice
	}
	return twice/2 + perim/2 + 1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	dirs := map[string][2]int64{"R": {1, 0}, "D": {0, 1}, "L": {-1, 0}, "U": {0, -1}}
	hex := [4][2]int64{{1, 0}, {0, 1}, {-1, 0}, {0, -1}}
	var s1, s2 []step
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Fields(line)
		n, _ := strconv.ParseInt(f[1], 10, 64)
		d := dirs[f[0]]
		s1 = append(s1, step{d[0], d[1], n})
		col := strings.Trim(f[2], "(#)")
		dist, _ := strconv.ParseInt(col[:5], 16, 64)
		h := hex[col[5]-'0']
		s2 = append(s2, step{h[0], h[1], dist})
	}
	fmt.Println(area(s1))
	fmt.Println(area(s2))
}
