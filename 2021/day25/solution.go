// Simulate: all east-facing move simultaneously (with wrap), then all south-facing; stop at the first step with no move.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var grid [][]byte
	for _, l := range strings.Fields(string(data)) {
		grid = append(grid, []byte(l))
	}
	h, w := len(grid), len(grid[0])
	steps := 0
	for {
		steps++
		moved := false
		for _, m := range []struct {
			ch     byte
			dy, dx int
		}{{'>', 0, 1}, {'v', 1, 0}} {
			var movers [][2]int
			for y := 0; y < h; y++ {
				for x := 0; x < w; x++ {
					if grid[y][x] == m.ch && grid[(y+m.dy)%h][(x+m.dx)%w] == '.' {
						movers = append(movers, [2]int{y, x})
					}
				}
			}
			for _, p := range movers {
				grid[p[0]][p[1]] = '.'
				grid[(p[0]+m.dy)%h][(p[1]+m.dx)%w] = m.ch
			}
			if len(movers) > 0 {
				moved = true
			}
		}
		if !moved {
			break
		}
	}
	fmt.Println(steps)
	fmt.Println("*")
}
