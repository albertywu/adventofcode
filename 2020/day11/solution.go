// Day 11: cellular automaton on seats. Part 1 counts 8 neighbours (leave at 4); part 2 looks along each ray to the first seat (leave at 5).
package main

import (
	"fmt"
	"os"
	"slices"
	"strings"
)

var grid []string
var H, W int

func inside(y, x int) bool { return y >= 0 && y < H && x >= 0 && x < W }

func settle(sight bool, limit int) int {
	var seats [][2]int
	idx := map[int]int{}
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			if grid[y][x] != '.' {
				idx[y*W+x] = len(seats)
				seats = append(seats, [2]int{y, x})
			}
		}
	}
	nb := make([][]int, len(seats))
	for i, s := range seats {
		for dy := -1; dy <= 1; dy++ {
			for dx := -1; dx <= 1; dx++ {
				if dy == 0 && dx == 0 {
					continue
				}
				ny, nx := s[0]+dy, s[1]+dx
				for sight && inside(ny, nx) && grid[ny][nx] == '.' {
					ny, nx = ny+dy, nx+dx
				}
				if inside(ny, nx) && grid[ny][nx] != '.' {
					nb[i] = append(nb[i], idx[ny*W+nx])
				}
			}
		}
	}
	occ := make([]bool, len(seats))
	for {
		next := make([]bool, len(seats))
		for i := range seats {
			n := 0
			for _, j := range nb[i] {
				if occ[j] {
					n++
				}
			}
			if occ[i] {
				next[i] = n < limit
			} else {
				next[i] = n == 0
			}
		}
		if slices.Equal(next, occ) {
			c := 0
			for _, o := range occ {
				if o {
					c++
				}
			}
			return c
		}
		occ = next
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	grid = strings.Fields(string(data))
	H, W = len(grid), len(grid[0])
	fmt.Println(settle(false, 4))
	fmt.Println(settle(true, 5))
}
