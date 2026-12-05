// Day 14: roll rocks north and sum load; part 2 runs 1e9 spin cycles using cycle detection on the grid state.
package main

import (
	"fmt"
	"os"
	"strings"
)

type Grid [][]byte

func tiltNorth(g Grid) Grid {
	h, w := len(g), len(g[0])
	out := make(Grid, h)
	for i := range g {
		out[i] = append([]byte{}, g[i]...)
	}
	for c := 0; c < w; c++ {
		free := 0
		for r := 0; r < h; r++ {
			if out[r][c] == '#' {
				free = r + 1
			} else if out[r][c] == 'O' {
				out[r][c] = '.'
				out[free][c] = 'O'
				free++
			}
		}
	}
	return out
}

func rotateCw(g Grid) Grid {
	h, w := len(g), len(g[0])
	out := make(Grid, w)
	for c := 0; c < w; c++ {
		out[c] = make([]byte, h)
		for r := 0; r < h; r++ {
			out[c][r] = g[h-1-r][c]
		}
	}
	return out
}

func spin(g Grid) Grid {
	for i := 0; i < 4; i++ {
		g = rotateCw(tiltNorth(g))
	}
	return g
}

func load(g Grid) int {
	s := 0
	for i, r := range g {
		for _, ch := range r {
			if ch == 'O' {
				s += len(g) - i
			}
		}
	}
	return s
}

func key(g Grid) string {
	var sb strings.Builder
	for _, r := range g {
		sb.Write(r)
	}
	return sb.String()
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var grid Grid
	for _, l := range strings.Fields(string(data)) {
		grid = append(grid, []byte(l))
	}
	fmt.Println(load(tiltNorth(grid)))
	const total = 1000000000
	seen := map[string]int{}
	g := grid
	for i := 0; i < total; {
		k := key(g)
		if j, ok := seen[k]; ok {
			l := i - j
			i += (total - i) / l * l
			seen = map[string]int{}
			if i >= total {
				break
			}
		}
		seen[k] = i
		g = spin(g)
		i++
	}
	fmt.Println(load(g))
}
