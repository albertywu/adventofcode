// Day 5: rules a|b as a set; an update is valid if sorting by the rules keeps it unchanged. Part 2 sums middles of re-sorted bad ones.
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	R := map[string]bool{}
	for _, l := range strings.Split(parts[0], "\n") {
		R[l] = true
	}
	cmp := func(a, b string) int {
		if R[a+"|"+b] {
			return -1
		}
		if R[b+"|"+a] {
			return 1
		}
		return 0
	}
	p1, p2 := 0, 0
	for _, l := range strings.Split(parts[1], "\n") {
		u := strings.Split(l, ",")
		s := slices.Clone(u)
		slices.SortFunc(s, cmp)
		if slices.Equal(s, u) {
			v, _ := strconv.Atoi(u[len(u)/2])
			p1 += v
		} else {
			v, _ := strconv.Atoi(s[len(s)/2])
			p2 += v
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
