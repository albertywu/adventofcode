// Part 1: per-column majority bit gives gamma, its complement epsilon. Part 2: repeatedly filter rows by the
// majority (ties -> 1) / minority (ties -> 0) bit of each column until one row remains.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func common(rs []string, i int) byte {
	ones := 0
	for _, r := range rs {
		if r[i] == '1' {
			ones++
		}
	}
	if 2*ones >= len(rs) {
		return '1'
	}
	return '0'
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	rows := strings.Fields(string(data))
	n := len(rows[0])
	g := make([]byte, n)
	for i := 0; i < n; i++ {
		g[i] = common(rows, i)
	}
	gv, _ := strconv.ParseInt(string(g), 2, 64)
	fmt.Println(gv * (^gv & (1<<n - 1)))

	rating := func(keepCommon bool) int64 {
		rs := rows
		for i := 0; i < n && len(rs) > 1; i++ {
			c := common(rs, i)
			var next []string
			for _, r := range rs {
				if (r[i] == c) == keepCommon {
					next = append(next, r)
				}
			}
			rs = next
		}
		v, _ := strconv.ParseInt(rs[0], 2, 64)
		return v
	}
	fmt.Println(rating(true) * rating(false))
}
