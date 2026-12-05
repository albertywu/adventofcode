// Simulate steps: +1 everywhere, cascade flashes (each flash adds 1 to its 8 neighbours), reset flashed cells to 0.
// Part 1: flashes in the first 100 steps. Part 2: first step on which all cells flash.
package main

import (
	"fmt"
	"os"
	"strings"
)

var g [][]int
var H, W int

func step() int {
	var stack [][2]int
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			g[r][c]++
			if g[r][c] == 10 {
				stack = append(stack, [2]int{r, c})
			}
		}
	}
	flashed := 0
	for len(stack) > 0 {
		p := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		flashed++
		for dr := -1; dr <= 1; dr++ {
			for dc := -1; dc <= 1; dc++ {
				a, b := p[0]+dr, p[1]+dc
				if (dr != 0 || dc != 0) && a >= 0 && a < H && b >= 0 && b < W {
					g[a][b]++
					if g[a][b] == 10 {
						stack = append(stack, [2]int{a, b})
					}
				}
			}
		}
	}
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			if g[r][c] > 9 {
				g[r][c] = 0
			}
		}
	}
	return flashed
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Fields(string(data)) {
		row := make([]int, len(l))
		for i := range l {
			row[i] = int(l[i] - '0')
		}
		g = append(g, row)
	}
	H, W = len(g), len(g[0])
	total, n, firstAll := 0, 0, 0
	for firstAll == 0 || n < 100 {
		n++
		f := step()
		if n <= 100 {
			total += f
		}
		if f == H*W && firstAll == 0 {
			firstAll = n
		}
	}
	fmt.Println(total)
	fmt.Println(firstAll)
}
