// Day 5: push seed intervals through each mapping stage, splitting intervals at mapping-range boundaries.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type iv struct{ lo, hi int }

func solve(intervals []iv, maps [][][3]int) int {
	for _, m := range maps {
		var out []iv
		todo := intervals
		for _, r := range m {
			dst, src, n := r[0], r[1], r[2]
			var rest []iv
			for _, x := range todo {
				a, b := max(x.lo, src), min(x.hi, src+n)
				if a < b {
					out = append(out, iv{a - src + dst, b - src + dst})
				}
				if x.lo < min(x.hi, src) {
					rest = append(rest, iv{x.lo, min(x.hi, src)})
				}
				if max(x.lo, src+n) < x.hi {
					rest = append(rest, iv{max(x.lo, src+n), x.hi})
				}
			}
			todo = rest
		}
		intervals = append(out, todo...) // uncovered parts map to themselves
	}
	best := intervals[0].lo
	for _, x := range intervals {
		best = min(best, x.lo)
	}
	return best
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	blocks := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	var seeds []int
	for _, f := range strings.Fields(strings.Split(blocks[0], ":")[1]) {
		n, _ := strconv.Atoi(f)
		seeds = append(seeds, n)
	}
	var maps [][][3]int
	for _, b := range blocks[1:] {
		var m [][3]int
		for _, l := range strings.Split(b, "\n")[1:] {
			f := strings.Fields(l)
			var r [3]int
			for i := 0; i < 3; i++ {
				r[i], _ = strconv.Atoi(f[i])
			}
			m = append(m, r)
		}
		maps = append(maps, m)
	}
	var s1, s2 []iv
	for _, s := range seeds {
		s1 = append(s1, iv{s, s + 1})
	}
	for i := 0; i+1 < len(seeds); i += 2 {
		s2 = append(s2, iv{seeds[i], seeds[i] + seeds[i+1]})
	}
	fmt.Println(solve(s1, maps))
	fmt.Println(solve(s2, maps))
}
