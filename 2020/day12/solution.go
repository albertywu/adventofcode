// Day 12: ferry navigation. Part 1 moves/turns the ship; part 2 moves a waypoint that the ship follows on F.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var dir = map[byte][2]int{'N': {0, 1}, 'S': {0, -1}, 'E': {1, 0}, 'W': {-1, 0}}

// rotate turns (x, y) counter-clockwise by deg (a multiple of 90).
func rotate(x, y, deg int) (int, int) {
	for i := 0; i < ((deg/90)%4+4)%4; i++ {
		x, y = -y, x
	}
	return x, y
}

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
	type cmd struct {
		c byte
		n int
	}
	var cmds []cmd
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f[1:])
		cmds = append(cmds, cmd{f[0], n})
	}
	x, y, hx, hy := 0, 0, 1, 0
	for _, c := range cmds {
		if d, ok := dir[c.c]; ok {
			x, y = x+d[0]*c.n, y+d[1]*c.n
		} else if c.c == 'L' {
			hx, hy = rotate(hx, hy, c.n)
		} else if c.c == 'R' {
			hx, hy = rotate(hx, hy, -c.n)
		} else {
			x, y = x+hx*c.n, y+hy*c.n
		}
	}
	fmt.Println(abs(x) + abs(y))
	x, y, hx, hy = 0, 0, 10, 1
	for _, c := range cmds {
		if d, ok := dir[c.c]; ok {
			hx, hy = hx+d[0]*c.n, hy+d[1]*c.n
		} else if c.c == 'L' {
			hx, hy = rotate(hx, hy, c.n)
		} else if c.c == 'R' {
			hx, hy = rotate(hx, hy, -c.n)
		} else {
			x, y = x+hx*c.n, y+hy*c.n
		}
	}
	fmt.Println(abs(x) + abs(y))
}
