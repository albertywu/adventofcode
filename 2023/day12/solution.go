// Day 12: count arrangements per row with a memoized DP over (position, group index).
// Part 2 unfolds each row five times (joined by '?').
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func count(s string, groups []int) int {
	n, m := len(s), len(groups)
	memo := make([][]int, n+1)
	for i := range memo {
		memo[i] = make([]int, m+1)
		for j := range memo[i] {
			memo[i][j] = -1
		}
	}
	var f func(i, j int) int
	f = func(i, j int) int {
		if i >= n {
			if j == m {
				return 1
			}
			return 0
		}
		if memo[i][j] >= 0 {
			return memo[i][j]
		}
		res := 0
		if s[i] != '#' {
			res += f(i+1, j)
		}
		if s[i] != '.' && j < m {
			g := groups[j]
			if i+g <= n && !strings.Contains(s[i:i+g], ".") && (i+g == n || s[i+g] != '#') {
				res += f(i+g+1, j+1)
			}
		}
		memo[i][j] = res
		return res
	}
	return f(0, 0)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		parts := strings.Fields(line)
		var groups []int
		for _, x := range strings.Split(parts[1], ",") {
			v, _ := strconv.Atoi(x)
			groups = append(groups, v)
		}
		p1 += count(parts[0], groups)
		var s5 []string
		var g5 []int
		for k := 0; k < 5; k++ {
			s5 = append(s5, parts[0])
			g5 = append(g5, groups...)
		}
		p2 += count(strings.Join(s5, "?"), g5)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
