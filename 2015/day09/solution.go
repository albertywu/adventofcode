// Day 9: shortest and longest Hamiltonian path over all permutations of the (few) locations.
package main

import (
	"fmt"
	"os"
	"strings"
)

var (
	dist        [][]int
	best, worst = 1 << 60, 0
)

func walk(last int, used []bool, count, total int) {
	if count == len(used) {
		best = min(best, total)
		worst = max(worst, total)
		return
	}
	for i := range used {
		if used[i] {
			continue
		}
		used[i] = true
		add := 0
		if last >= 0 {
			add = dist[last][i]
		}
		walk(i, used, count+1, total+add)
		used[i] = false
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	idx := map[string]int{}
	type edge struct{ a, b, d int }
	var edges []edge
	id := func(s string) int {
		if v, ok := idx[s]; ok {
			return v
		}
		idx[s] = len(idx)
		return idx[s]
	}
	for _, line := range strings.Split(string(b), "\n") {
		f := strings.Fields(line)
		if len(f) != 5 {
			continue
		}
		var d int
		fmt.Sscan(f[4], &d)
		edges = append(edges, edge{id(f[0]), id(f[2]), d})
	}
	n := len(idx)
	dist = make([][]int, n)
	for i := range dist {
		dist[i] = make([]int, n)
	}
	for _, e := range edges {
		dist[e.a][e.b], dist[e.b][e.a] = e.d, e.d
	}
	walk(-1, make([]bool, n), 0, 0)
	fmt.Println(best)
	fmt.Println(worst)
}
