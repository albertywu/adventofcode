// Part 1: count triangles containing a node starting with 't'. Part 2: maximum clique via Bron-Kerbosch with pivoting.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

var adj map[string]map[string]bool
var best []string

func inter(s, t map[string]bool) map[string]bool {
	out := map[string]bool{}
	for k := range s {
		if t[k] {
			out[k] = true
		}
	}
	return out
}

func bk(r []string, p, x map[string]bool) {
	if len(p) == 0 && len(x) == 0 {
		if len(r) > len(best) {
			best = append([]string{}, r...)
		}
		return
	}
	u, ub := "", -1
	for _, set := range []map[string]bool{p, x} {
		for v := range set {
			if k := len(inter(adj[v], p)); k > ub {
				ub, u = k, v
			}
		}
	}
	var cand []string
	for v := range p {
		if !adj[u][v] {
			cand = append(cand, v)
		}
	}
	for _, v := range cand {
		bk(append(r, v), inter(p, adj[v]), inter(x, adj[v]))
		delete(p, v)
		x[v] = true
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	adj = map[string]map[string]bool{}
	link := func(a, b string) {
		if adj[a] == nil {
			adj[a] = map[string]bool{}
		}
		adj[a][b] = true
	}
	for _, line := range strings.Fields(string(data)) {
		p := strings.Split(line, "-")
		link(p[0], p[1])
		link(p[1], p[0])
	}
	count := 0
	for a := range adj {
		for b := range adj[a] {
			if b <= a {
				continue
			}
			for c := range adj[a] {
				if c <= b || !adj[b][c] {
					continue
				}
				if a[0] == 't' || b[0] == 't' || c[0] == 't' {
					count++
				}
			}
		}
	}
	fmt.Println(count)
	all := map[string]bool{}
	for k := range adj {
		all[k] = true
	}
	bk(nil, all, map[string]bool{})
	sort.Strings(best)
	fmt.Println(strings.Join(best, ","))
}
