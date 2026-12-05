// Walk the single path to get each track cell's distance; a cheat of length d<=L from a to b saves dist[b]-dist[a]-d.
package main

import (
	"fmt"
	"os"
	"strings"
)

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g := strings.Fields(string(data))
	H, W := len(g), len(g[0])
	dist := make([]int, H*W)
	for i := range dist {
		dist[i] = -1
	}
	s := 0
	for r := range g {
		for c := range g[r] {
			if g[r][c] == 'S' {
				s = r*W + c
			}
		}
	}
	dist[s] = 0
	q := []int{s}
	dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	for i := 0; i < len(q); i++ {
		p := q[i]
		r, c := p/W, p%W
		for _, d := range dirs {
			nr, nc := r+d[0], c+d[1]
			if g[nr][nc] != '#' && dist[nr*W+nc] < 0 {
				dist[nr*W+nc] = dist[p] + 1
				q = append(q, nr*W+nc)
			}
		}
	}
	count := func(L int) int {
		t := 0
		for _, p := range q {
			r, c := p/W, p%W
			for dr := -L; dr <= L; dr++ {
				nr := r + dr
				if nr < 0 || nr >= H {
					continue
				}
				rem := L - abs(dr)
				for dc := -rem; dc <= rem; dc++ {
					nc := c + dc
					m := abs(dr) + abs(dc)
					if m < 2 || nc < 0 || nc >= W {
						continue
					}
					e := dist[nr*W+nc]
					if e >= 0 && e-dist[p]-m >= 100 {
						t++
					}
				}
			}
		}
		return t
	}
	fmt.Println(count(2))
	fmt.Println(count(20))
}
