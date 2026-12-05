// Day 18: part 1 counts cube faces not touching another cube; part 2 flood-fills the surrounding air and counts only
// faces touching that outside air.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type P [3]int

var dirs = []P{{1, 0, 0}, {-1, 0, 0}, {0, 1, 0}, {0, -1, 0}, {0, 0, 1}, {0, 0, -1}}

func add(p, d P) P { return P{p[0] + d[0], p[1] + d[1], p[2] + d[2]} }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var cubes []P
	set := map[P]bool{}
	lo, hi := 1000, -1000
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		var p P
		for i, s := range strings.Split(l, ",") {
			p[i], _ = strconv.Atoi(strings.TrimSpace(s))
			lo, hi = min(lo, p[i]), max(hi, p[i])
		}
		cubes = append(cubes, p)
		set[p] = true
	}
	lo--
	hi++
	p1 := 0
	for _, c := range cubes {
		for _, d := range dirs {
			if !set[add(c, d)] {
				p1++
			}
		}
	}
	fmt.Println(p1)
	start := P{lo, lo, lo}
	air := map[P]bool{start: true}
	q := []P{start}
	for h := 0; h < len(q); h++ {
		for _, d := range dirs {
			n := add(q[h], d)
			in := true
			for _, v := range n {
				if v < lo || v > hi {
					in = false
				}
			}
			if in && !set[n] && !air[n] {
				air[n] = true
				q = append(q, n)
			}
		}
	}
	p2 := 0
	for _, c := range cubes {
		for _, d := range dirs {
			if air[add(c, d)] {
				p2++
			}
		}
	}
	fmt.Println(p2)
}
