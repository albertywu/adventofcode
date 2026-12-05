// Day 24: part 1 iterates the flat 5x5 automaton until a layout repeats (biodiversity = bit mask).
// Part 2 is the same rules on recursively nested grids, tracked as a sparse set of (x, y, level) bugs.
package main

import (
	"fmt"
	"os"
	"strings"
)

const minutes = 200

type cell struct{ x, y, l int }

var dirs = [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}

func step(bugs map[cell]bool, neighbors func(cell) []cell) map[cell]bool {
	counts := map[cell]int{}
	for b := range bugs {
		for _, n := range neighbors(b) {
			counts[n]++
		}
	}
	next := map[cell]bool{}
	for c, k := range counts {
		if k == 1 || (k == 2 && !bugs[c]) {
			next[c] = true
		}
	}
	return next
}

func flatNeighbors(c cell) []cell {
	var out []cell
	for _, d := range dirs {
		nx, ny := c.x+d[0], c.y+d[1]
		if nx >= 0 && nx < 5 && ny >= 0 && ny < 5 {
			out = append(out, cell{nx, ny, 0})
		}
	}
	return out
}

func recNeighbors(c cell) []cell {
	var out []cell
	for _, d := range dirs {
		nx, ny := c.x+d[0], c.y+d[1]
		switch {
		case nx < 0 || nx > 4 || ny < 0 || ny > 4:
			out = append(out, cell{2 + d[0], 2 + d[1], c.l - 1})
		case nx == 2 && ny == 2:
			for i := 0; i < 5; i++ {
				switch {
				case d[0] > 0:
					out = append(out, cell{0, i, c.l + 1})
				case d[0] < 0:
					out = append(out, cell{4, i, c.l + 1})
				case d[1] > 0:
					out = append(out, cell{i, 0, c.l + 1})
				default:
					out = append(out, cell{i, 4, c.l + 1})
				}
			}
		default:
			out = append(out, cell{nx, ny, c.l})
		}
	}
	return out
}

func key(bugs map[cell]bool) uint32 {
	var k uint32
	for c := range bugs {
		k |= 1 << (c.y*5 + c.x)
	}
	return k
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	rows := strings.Fields(string(data))
	start := map[cell]bool{}
	for y := 0; y < 5; y++ {
		for x := 0; x < 5; x++ {
			if rows[y][x] == '#' {
				start[cell{x, y, 0}] = true
			}
		}
	}
	bugs := start
	seen := map[uint32]bool{}
	for !seen[key(bugs)] {
		seen[key(bugs)] = true
		bugs = step(bugs, flatNeighbors)
	}
	fmt.Println(key(bugs))

	bugs = map[cell]bool{}
	for c := range start {
		if c.x != 2 || c.y != 2 {
			bugs[c] = true
		}
	}
	for i := 0; i < minutes; i++ {
		bugs = step(bugs, recNeighbors)
	}
	fmt.Println(len(bugs))
}
