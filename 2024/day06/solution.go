// Day 6: simulate the guard (turn right at '#'). Part 2: try an obstacle on each visited cell, detect loops by repeated (pos, dir).
package main

import (
	"fmt"
	"os"
	"strings"
)

var (
	H, W   int
	wall   []bool
	sr, sc int
	DR     = [4]int{-1, 0, 1, 0}
	DC     = [4]int{0, 1, 0, -1}
)

// walk returns the visited cells, or nil on a loop.
func walk(extra int) []int {
	seen := make([]bool, H*W*4)
	var cells []int
	r, c, d := sr, sc, 0
	for {
		k := (r*W+c)*4 + d
		if seen[k] {
			return nil
		}
		b := k - d
		if !(seen[b] || seen[b+1] || seen[b+2] || seen[b+3]) {
			cells = append(cells, r*W+c)
		}
		seen[k] = true
		nr, nc := r+DR[d], c+DC[d]
		if nr < 0 || nr >= H || nc < 0 || nc >= W {
			return cells
		}
		if wall[nr*W+nc] || nr*W+nc == extra {
			d = (d + 1) % 4
		} else {
			r, c = nr, nc
		}
	}
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	var g []string
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) != "" {
			g = append(g, strings.TrimSpace(l))
		}
	}
	H, W = len(g), len(g[0])
	wall = make([]bool, H*W)
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			wall[r*W+c] = g[r][c] == '#'
			if g[r][c] == '^' {
				sr, sc = r, c
			}
		}
	}
	path := walk(-1)
	fmt.Println(len(path))
	p2 := 0
	for _, q := range path {
		if q != sr*W+sc && walk(q) == nil {
			p2++
		}
	}
	fmt.Println(p2)
}
