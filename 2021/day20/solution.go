// Enhance on a grid that grows by 1 each step; the infinite background is tracked (it flips if rule[0] is '#').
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
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	var rule [512]int
	for i, c := range strings.ReplaceAll(parts[0], "\n", "") {
		if c == '#' {
			rule[i] = 1
		}
	}
	var grid [][]int
	for _, l := range strings.Split(parts[1], "\n") {
		row := make([]int, len(l))
		for x, c := range l {
			if c == '#' {
				row[x] = 1
			}
		}
		grid = append(grid, row)
	}
	bg := 0
	for i := 1; i <= 50; i++ {
		h, w := len(grid), len(grid[0])
		at := func(y, x int) int {
			if y >= 0 && y < h && x >= 0 && x < w {
				return grid[y][x]
			}
			return bg
		}
		out := make([][]int, h+2)
		for y := -1; y <= h; y++ {
			row := make([]int, w+2)
			for x := -1; x <= w; x++ {
				idx := 0
				for dy := -1; dy <= 1; dy++ {
					for dx := -1; dx <= 1; dx++ {
						idx = idx*2 + at(y+dy, x+dx)
					}
				}
				row[x+1] = rule[idx]
			}
			out[y+1] = row
		}
		grid = out
		if bg == 1 {
			bg = rule[511]
		} else {
			bg = rule[0]
		}
		if i == 2 || i == 50 {
			sum := 0
			for _, r := range grid {
				for _, v := range r {
					sum += v
				}
			}
			fmt.Println(sum)
		}
	}
}
