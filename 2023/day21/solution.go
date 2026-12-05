// Day 21: BFS distances on the infinitely tiled map. Part 2: reachable count is quadratic in k for steps = r + k*size, so fit through k=0,1,2.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ r, c int }

func mod(a, n int) int { return ((a % n) + n) % n }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	grid := strings.Fields(string(data))
	n := len(grid)
	var start pt
	for r, row := range grid {
		if i := strings.IndexByte(row, 'S'); i >= 0 {
			start = pt{r, i}
		}
	}
	const steps = 26501365
	rem, k := steps%n, steps/n
	limit := rem + 2*n
	dist := map[pt]int{start: 0}
	frontier := []pt{start}
	for d := 1; d <= limit; d++ {
		var next []pt
		for _, p := range frontier {
			for _, q := range []pt{{p.r + 1, p.c}, {p.r - 1, p.c}, {p.r, p.c + 1}, {p.r, p.c - 1}} {
				if _, ok := dist[q]; !ok && grid[mod(q.r, n)][mod(q.c, n)] != '#' {
					dist[q] = d
					next = append(next, q)
				}
			}
		}
		frontier = next
	}
	reach := func(s int) int64 {
		var cnt int64
		for _, d := range dist {
			if d <= s && d%2 == s%2 {
				cnt++
			}
		}
		return cnt
	}
	fmt.Println(reach(64))
	a0, a1, a2 := reach(rem), reach(rem+n), reach(rem+2*n)
	K := int64(k)
	fmt.Println(a0 + K*(a1-a0) + K*(K-1)/2*(a2-2*a1+a0))
}
