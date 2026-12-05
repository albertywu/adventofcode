// Day 10: DFS uphill from each 0; part 1 counts distinct reachable 9s, part 2 counts distinct trails (paths).
package main

import (
	"fmt"
	"os"
	"strings"
)

var g [][]int
var H, W int

func walk(r, c int, ends *[]int) {
	if g[r][c] == 9 {
		*ends = append(*ends, r*W+c)
		return
	}
	for _, d := range [4][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
		y, x := r+d[0], c+d[1]
		if y >= 0 && y < H && x >= 0 && x < W && g[y][x] == g[r][c]+1 {
			walk(y, x, ends)
		}
	}
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	for _, l := range strings.Split(string(data), "\n") {
		l = strings.TrimSpace(l)
		if l == "" {
			continue
		}
		row := make([]int, len(l))
		for i := range l {
			row[i] = int(l[i] - '0')
		}
		g = append(g, row)
	}
	H, W = len(g), len(g[0])
	p1, p2 := 0, 0
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			if g[r][c] == 0 {
				var e []int
				walk(r, c, &e)
				set := map[int]bool{}
				for _, v := range e {
					set[v] = true
				}
				p1 += len(set)
				p2 += len(e)
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
