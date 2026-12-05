// Smallest group size first, minimise product among sum-matching combos, requiring the rest to split into the other groups.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func canSplit(items []int, groups, target int) bool {
	if groups == 1 {
		return true
	}
	used := make([]bool, len(items))
	var rec func(i, s int) bool
	rec = func(i, s int) bool {
		if s == target {
			var rest []int
			for j, x := range items {
				if !used[j] {
					rest = append(rest, x)
				}
			}
			return canSplit(rest, groups-1, target)
		}
		if s > target || i == len(items) {
			return false
		}
		used[i] = true
		ok := rec(i+1, s+items[i])
		used[i] = false
		return ok || rec(i+1, s)
	}
	return rec(0, 0)
}

func solve(w []int, groups int) int64 {
	total := 0
	for _, x := range w {
		total += x
	}
	target := total / groups
	for k := 1; k <= len(w); k++ {
		best := int64(-1)
		pick := make([]bool, len(w))
		var rec func(i, left, sum int, qe int64)
		rec = func(i, left, sum int, qe int64) {
			if sum > target {
				return
			}
			if left == 0 {
				if sum != target || (best >= 0 && qe >= best) {
					return
				}
				var rest []int
				for j, x := range w {
					if !pick[j] {
						rest = append(rest, x)
					}
				}
				if canSplit(rest, groups-1, target) {
					best = qe
				}
				return
			}
			if len(w)-i < left {
				return
			}
			pick[i] = true
			rec(i+1, left-1, sum+w[i], qe*int64(w[i]))
			pick[i] = false
			rec(i+1, left, sum, qe)
		}
		rec(0, k, 0, 1)
		if best >= 0 {
			return best
		}
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var w []int
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f)
		w = append(w, n)
	}
	fmt.Println(solve(w, 3))
	fmt.Println(solve(w, 4))
}
