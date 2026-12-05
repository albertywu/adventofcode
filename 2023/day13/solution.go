// Day 13: mirror lines. Count mismatching cells across each candidate line; part 1 wants 0, part 2 exactly 1.
package main

import (
	"fmt"
	"os"
	"strings"
)

func summarize(g []string, want int) int {
	h, w := len(g), len(g[0])
	for r := 1; r < h; r++ {
		bad := 0
		for k := 0; k < min(r, h-r); k++ {
			for c := 0; c < w; c++ {
				if g[r-1-k][c] != g[r+k][c] {
					bad++
				}
			}
		}
		if bad == want {
			return 100 * r
		}
	}
	for c := 1; c < w; c++ {
		bad := 0
		for k := 0; k < min(c, w-c); k++ {
			for y := 0; y < h; y++ {
				if g[y][c-1-k] != g[y][c+k] {
					bad++
				}
			}
		}
		if bad == want {
			return c
		}
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, b := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		g := strings.Split(b, "\n")
		p1 += summarize(g, 0)
		p2 += summarize(g, 1)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
