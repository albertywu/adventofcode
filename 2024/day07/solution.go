// Day 7: DFS over left-to-right operator choices (+, *, and || for part 2), pruning once the value exceeds the target.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func ok(t int64, n []int64, i int, cur int64, cat bool) bool {
	if cur > t {
		return false
	}
	if i == len(n) {
		return cur == t
	}
	if ok(t, n, i+1, cur+n[i], cat) || ok(t, n, i+1, cur*n[i], cat) {
		return true
	}
	if cat {
		m := int64(1)
		for m <= n[i] {
			m *= 10
		}
		return ok(t, n, i+1, cur*m+n[i], cat)
	}
	return false
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	var p1, p2 int64
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		parts := strings.Split(l, ":")
		t, _ := strconv.ParseInt(parts[0], 10, 64)
		var n []int64
		for _, f := range strings.Fields(parts[1]) {
			v, _ := strconv.ParseInt(f, 10, 64)
			n = append(n, v)
		}
		if ok(t, n, 1, n[0], false) {
			p1 += t
		}
		if ok(t, n, 1, n[0], true) {
			p2 += t
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
