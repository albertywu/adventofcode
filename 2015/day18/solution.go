// Game of life on the grid for 100 steps; part 2 forces the four corners to stay on.
package main

import (
	"fmt"
	"os"
	"strings"
)

var lines []string
var H, W int

func run(stuck bool) int {
	g := make([][]bool, H)
	for y := range g {
		g[y] = make([]bool, W)
		for x := range g[y] {
			g[y][x] = lines[y][x] == '#'
		}
	}
	pin := func() {
		if stuck {
			g[0][0], g[0][W-1], g[H-1][0], g[H-1][W-1] = true, true, true, true
		}
	}
	pin()
	for s := 0; s < 100; s++ {
		n := make([][]bool, H)
		for y := range n {
			n[y] = make([]bool, W)
			for x := range n[y] {
				c := 0
				for j := max(0, y-1); j < min(H, y+2); j++ {
					for i := max(0, x-1); i < min(W, x+2); i++ {
						if g[j][i] {
							c++
						}
					}
				}
				if g[y][x] {
					c--
				}
				n[y][x] = c == 3 || (g[y][x] && c == 2)
			}
		}
		g = n
		pin()
	}
	total := 0
	for _, r := range g {
		for _, v := range r {
			if v {
				total++
			}
		}
	}
	return total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) != "" {
			lines = append(lines, strings.TrimSpace(l))
		}
	}
	H, W = len(lines), len(lines[0])
	fmt.Println(run(false))
	fmt.Println(run(true))
}
