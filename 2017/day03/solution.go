// Walk the spiral square by square. Part 1: Manhattan distance of square n. Part 2: neighbour-sum values until > n.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type pt struct{ x, y int }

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
	b, _ := os.ReadFile(path)
	n, _ := strconv.Atoi(strings.TrimSpace(string(b)))
	seen := map[pt]bool{{0, 0}: true}
	vals := map[pt]int{{0, 0}: 1}
	x, y, dx, dy := 0, 0, 1, 0
	p1, p2 := -1, -1
	if n == 1 {
		p1 = 0
	}
	for i := 2; p1 < 0 || p2 < 0; i++ {
		x, y = x+dx, y+dy
		seen[pt{x, y}] = true
		v := 0
		for a := -1; a <= 1; a++ {
			for c := -1; c <= 1; c++ {
				v += vals[pt{x + a, y + c}]
			}
		}
		vals[pt{x, y}] = v
		if i == n {
			p1 = abs(x) + abs(y)
		}
		if p2 < 0 && v > n {
			p2 = v
		}
		ldx, ldy := -dy, dx // turn left if that square is free
		if !seen[pt{x + ldx, y + ldy}] {
			dx, dy = ldx, ldy
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
