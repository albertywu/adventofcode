// Day 16: trace light through mirrors/splitters with an explicit stack over (row, col, dir) states; part 2 tries every edge entry.
package main

import (
	"fmt"
	"os"
	"strings"
)

var grid []string
var H, W int
var DR = [4]int{-1, 0, 1, 0} // up right down left
var DC = [4]int{0, 1, 0, -1}
var SLASH = [4]int{1, 0, 3, 2}
var BACK = [4]int{3, 2, 1, 0}

type state struct{ r, c, d int }

func energized(r0, c0, d0 int) int {
	seen := make([]bool, H*W*4)
	cells := make([]bool, H*W)
	count := 0
	stack := []state{{r0, c0, d0}}
	for len(stack) > 0 {
		s := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if s.r < 0 || s.r >= H || s.c < 0 || s.c >= W {
			continue
		}
		k := (s.r*W+s.c)*4 + s.d
		if seen[k] {
			continue
		}
		seen[k] = true
		if !cells[s.r*W+s.c] {
			cells[s.r*W+s.c] = true
			count++
		}
		var dirs []int
		switch ch := grid[s.r][s.c]; {
		case ch == '/':
			dirs = []int{SLASH[s.d]}
		case ch == '\\':
			dirs = []int{BACK[s.d]}
		case ch == '|' && s.d%2 == 1:
			dirs = []int{0, 2}
		case ch == '-' && s.d%2 == 0:
			dirs = []int{1, 3}
		default:
			dirs = []int{s.d}
		}
		for _, nd := range dirs {
			stack = append(stack, state{s.r + DR[nd], s.c + DC[nd], nd})
		}
	}
	return count
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	grid = strings.Fields(string(data))
	H, W = len(grid), len(grid[0])
	fmt.Println(energized(0, 0, 1))
	best := 0
	for i := 0; i < H; i++ {
		best = max(best, energized(i, 0, 1), energized(i, W-1, 3))
	}
	for j := 0; j < W; j++ {
		best = max(best, energized(0, j, 2), energized(H-1, j, 0))
	}
	fmt.Println(best)
}
