// Day 25: find the 3-edge cut with unit-capacity max-flow (BFS augmenting paths) from a fixed source to every other node.
// A sink on the far side has max flow exactly 3; the residual-reachable set from the source is then one component. Part 2 is the free star.
package main

import (
	"fmt"
	"os"
	"strings"
)

var adj [][]int
var to, capa []int
var n int

func maxFlow(s, t, limit int) (int, int) {
	res := append([]int{}, capa...)
	flow := 0
	for flow < limit {
		prev := make([]int, n)
		for i := range prev {
			prev[i] = -2
		}
		prev[s] = -1
		q := []int{s}
		for h := 0; h < len(q) && prev[t] == -2; h++ {
			u := q[h]
			for _, e := range adj[u] {
				if res[e] > 0 && prev[to[e]] == -2 {
					prev[to[e]] = e
					q = append(q, to[e])
				}
			}
		}
		if prev[t] == -2 {
			size := 0
			for _, p := range prev {
				if p != -2 {
					size++
				}
			}
			return flow, size
		}
		for v := t; v != s; v = to[prev[v]^1] {
			res[prev[v]]--
			res[prev[v]^1]++
		}
		flow++
	}
	return flow, 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	ids := map[string]int{}
	nid := func(s string) int {
		if _, ok := ids[s]; !ok {
			ids[s] = len(ids)
		}
		return ids[s]
	}
	var edges [][2]int
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		parts := strings.Split(line, ": ")
		a := nid(parts[0])
		for _, b := range strings.Fields(parts[1]) {
			edges = append(edges, [2]int{a, nid(b)})
		}
	}
	n = len(ids)
	adj = make([][]int, n)
	for _, e := range edges {
		for _, uv := range [][2]int{{e[0], e[1]}, {e[1], e[0]}} {
			adj[uv[0]] = append(adj[uv[0]], len(to))
			to = append(to, uv[1])
			capa = append(capa, 1)
		}
	}
	for t := 1; t < n; t++ {
		if flow, size := maxFlow(0, t, 4); flow == 3 {
			fmt.Println(size * (n - size))
			break
		}
	}
	fmt.Println("*")
}
