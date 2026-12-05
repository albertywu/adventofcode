// For each tree look in 4 directions: visible if all trees on one side are shorter (p1); scenic score = product of view distances (p2).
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
	var g []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			g = append(g, l)
		}
	}
	R, C := len(g), len(g[0])
	dirs := [][2]int{{0, 1}, {0, -1}, {1, 0}, {-1, 0}}
	p1, p2 := 0, 0
	for r := 0; r < R; r++ {
		for c := 0; c < C; c++ {
			visible, score := false, 1
			for _, d := range dirs {
				rr, cc, dist, blocked := r+d[0], c+d[1], 0, false
				for rr >= 0 && rr < R && cc >= 0 && cc < C {
					dist++
					if g[rr][cc] >= g[r][c] {
						blocked = true
						break
					}
					rr += d[0]
					cc += d[1]
				}
				if !blocked {
					visible = true
				}
				score *= dist
			}
			if visible {
				p1++
			}
			if score > p2 {
				p2 = score
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
