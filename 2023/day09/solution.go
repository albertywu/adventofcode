// Day 9: extrapolate with repeated differences; next value = sum of last elements, previous = same on reversed row.
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

func extrap(v []int) int {
	if !slices.ContainsFunc(v, func(x int) bool { return x != 0 }) {
		return 0
	}
	d := make([]int, len(v)-1)
	for i := range d {
		d[i] = v[i+1] - v[i]
	}
	return v[len(v)-1] + extrap(d)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, l := range strings.Split(string(data), "\n") {
		if l == "" {
			continue
		}
		var r []int
		for _, f := range strings.Fields(l) {
			n, _ := strconv.Atoi(f)
			r = append(r, n)
		}
		p1 += extrap(r)
		slices.Reverse(r)
		p2 += extrap(r)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
