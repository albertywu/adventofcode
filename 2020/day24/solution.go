// Hex grid in axial coordinates: flip tiles per path, then 100 rounds of the black-tile automaton.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ q, r int }

var dirs = map[string]pt{"e": {1, 0}, "w": {-1, 0}, "ne": {1, -1}, "nw": {0, -1}, "se": {0, 1}, "sw": {-1, 1}}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	black := map[pt]bool{}
	for _, line := range strings.Fields(string(data)) {
		var p pt
		for i := 0; i < len(line); {
			n := 1
			if line[i] == 'n' || line[i] == 's' {
				n = 2
			}
			d := dirs[line[i:i+n]]
			p.q += d.q
			p.r += d.r
			i += n
		}
		if black[p] {
			delete(black, p)
		} else {
			black[p] = true
		}
	}
	fmt.Println(len(black))
	for day := 0; day < 100; day++ {
		cnt := map[pt]int{}
		for p := range black {
			for _, d := range dirs {
				cnt[pt{p.q + d.q, p.r + d.r}]++
			}
		}
		next := map[pt]bool{}
		for p, n := range cnt {
			if n == 2 || (n == 1 && black[p]) {
				next[p] = true
			}
		}
		black = next
	}
	fmt.Println(len(black))
}
