// Day 24: BFS by minute over the set of reachable cells; a cell is blocked at time t if a blizzard that started in
// its row/column has wrapped onto it (checked with modular arithmetic). Part 2 = start->end->start->end.
package main

import (
	"fmt"
	"os"
	"strings"
)

type P struct{ r, c int }

var (
	g          []string
	H, W       int
	start, end P
)

func mod(a, m int) int { return ((a % m) + m) % m }

func free(r, c, t int) bool {
	if (P{r, c}) == start || (P{r, c}) == end {
		return true
	}
	if r < 1 || r > H || c < 1 || c > W {
		return false
	}
	i, j := r-1, c-1
	return g[r][1+mod(j-t, W)] != '>' && g[r][1+mod(j+t, W)] != '<' &&
		g[1+mod(i+t, H)][c] != '^' && g[1+mod(i-t, H)][c] != 'v'
}

func trip(a, b P, t int) int {
	cur := map[P]bool{a: true}
	for !cur[b] {
		t++
		next := map[P]bool{}
		for p := range cur {
			for _, d := range []P{{0, 0}, {1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				if free(p.r+d.r, p.c+d.c, t) {
					next[P{p.r + d.r, p.c + d.c}] = true
				}
			}
		}
		cur = next
	}
	return t
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			g = append(g, l)
		}
	}
	H, W = len(g)-2, len(g[0])-2
	start = P{0, strings.Index(g[0], ".")}
	end = P{H + 1, strings.Index(g[len(g)-1], ".")}
	t1 := trip(start, end, 0)
	fmt.Println(t1)
	fmt.Println(trip(start, end, trip(end, start, t1)))
}
