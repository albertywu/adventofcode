// Day 9: part 1 first number that is not a sum of two of the previous 25; part 2 contiguous run summing to it (sliding window).
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

const W = 25

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var n []int
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.Atoi(f)
		n = append(n, v)
	}
	ok := func(i int) bool {
		for a := i - W; a < i; a++ {
			for b := a + 1; b < i; b++ {
				if n[a] != n[b] && n[a]+n[b] == n[i] {
					return true
				}
			}
		}
		return false
	}
	t := 0
	for i := W; i < len(n); i++ {
		if !ok(i) {
			t = n[i]
			break
		}
	}
	fmt.Println(t)
	lo, s := 0, 0
	for hi := range n {
		s += n[hi]
		for s > t {
			s -= n[lo]
			lo++
		}
		if s == t && hi > lo {
			r := n[lo : hi+1]
			fmt.Println(slices.Min(r) + slices.Max(r))
			break
		}
	}
}
