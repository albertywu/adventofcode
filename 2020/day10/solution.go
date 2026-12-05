// Day 10: sorted adapters; part 1 = (#1-diffs)*(#3-diffs); part 2 = DP count of valid chains (steps of 1..3).
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	a := []int{0}
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.Atoi(f)
		a = append(a, v)
	}
	slices.Sort(a)
	a = append(a, a[len(a)-1]+3)
	d1, d3 := 0, 0
	ways := map[int]int64{0: 1}
	for i := 1; i < len(a); i++ {
		switch a[i] - a[i-1] {
		case 1:
			d1++
		case 3:
			d3++
		}
		ways[a[i]] = ways[a[i]-1] + ways[a[i]-2] + ways[a[i]-3]
	}
	fmt.Println(d1 * d3)
	fmt.Println(ways[a[len(a)-1]])
}
