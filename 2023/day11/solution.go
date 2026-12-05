// Day 11: sum of pairwise Manhattan distances after expanding empty rows/cols.
// Expand each coordinate, then sum pair distances per axis via sorted prefix sums.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var gal [][2]int
	for r, l := range strings.Fields(string(data)) {
		for c, ch := range l {
			if ch == '#' {
				gal = append(gal, [2]int{r, c})
			}
		}
	}
	solve := func(factor int) int {
		sum := 0
		for idx := 0; idx < 2; idx++ {
			occ := map[int]bool{}
			for _, g := range gal {
				occ[g[idx]] = true
			}
			out := []int{}
			for _, g := range gal {
				empty := 0
				for k := 0; k < g[idx]; k++ {
					if !occ[k] {
						empty++
					}
				}
				out = append(out, g[idx]+empty*(factor-1))
			}
			sort.Ints(out)
			prefix := 0
			for i, x := range out {
				sum += x*i - prefix
				prefix += x
			}
		}
		return sum
	}
	fmt.Println(solve(2))
	fmt.Println(solve(1000000))
}
