// Part 1: count viable pairs. Part 2: BFS over (empty node, goal data) positions; huge nodes act as walls.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type node struct{ size, used, avail int }
type state struct{ ex, ey, gx, gy int }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`node-x(\d+)-y(\d+)\s+(\d+)T\s+(\d+)T\s+(\d+)T`)
	nodes := map[[2]int]node{}
	W := 0
	for _, l := range strings.Split(string(data), "\n") {
		m := re.FindStringSubmatch(l)
		if m == nil {
			continue
		}
		v := make([]int, 5)
		for i := range v {
			v[i], _ = strconv.Atoi(m[i+1])
		}
		nodes[[2]int{v[0], v[1]}] = node{v[2], v[3], v[4]}
		if v[0] > W {
			W = v[0]
		}
	}
	pairs := 0
	for pa, a := range nodes {
		for pb, b := range nodes {
			if pa != pb && a.used > 0 && a.used <= b.avail {
				pairs++
			}
		}
	}
	fmt.Println(pairs)

	var empty [2]int
	esize := 0
	for p, n := range nodes {
		if n.used == 0 {
			empty, esize = p, n.size
		}
	}
	start := state{empty[0], empty[1], W, 0}
	seen := map[state]bool{start: true}
	q := []state{start}
	for d := 0; len(q) > 0; d++ {
		var nq []state
		for _, s := range q {
			if s.gx == 0 && s.gy == 0 {
				fmt.Println(d)
				return
			}
			for _, dd := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				nx, ny := s.ex+dd[0], s.ey+dd[1]
				n, ok := nodes[[2]int{nx, ny}]
				if !ok || n.used > esize {
					continue
				}
				ns := state{nx, ny, s.gx, s.gy}
				if nx == s.gx && ny == s.gy {
					ns.gx, ns.gy = s.ex, s.ey
				}
				if !seen[ns] {
					seen[ns] = true
					nq = append(nq, ns)
				}
			}
		}
		q = nq
	}
}
