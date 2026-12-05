// Store every rotation/flip of each rule in a map; enhance the grid block by block (5 and 18 iterations).
package main

import (
	"fmt"
	"os"
	"strings"
)

func rot(g []string) []string {
	n := len(g)
	out := make([]string, n)
	for r := 0; r < n; r++ {
		b := make([]byte, n)
		for c := 0; c < n; c++ {
			b[c] = g[n-1-c][r]
		}
		out[r] = string(b)
	}
	return out
}

func flip(g []string) []string {
	out := make([]string, len(g))
	for i, row := range g {
		b := []byte(row)
		for l, r := 0, len(b)-1; l < r; l, r = l+1, r-1 {
			b[l], b[r] = b[r], b[l]
		}
		out[i] = string(b)
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	rules := map[string][]string{}
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.Contains(line, "=>") {
			continue
		}
		parts := strings.Split(strings.TrimSpace(line), " => ")
		g := strings.Split(parts[0], "/")
		for i := 0; i < 4; i++ {
			rules[strings.Join(g, "/")] = strings.Split(parts[1], "/")
			rules[strings.Join(flip(g), "/")] = strings.Split(parts[1], "/")
			g = rot(g)
		}
	}
	run := func(iters int) int {
		g := []string{".#.", "..#", "###"}
		for it := 0; it < iters; it++ {
			n := len(g)
			k := 3
			if n%2 == 0 {
				k = 2
			}
			var next []string
			for r := 0; r < n; r += k {
				var blocks [][]string
				for c := 0; c < n; c += k {
					key := make([]string, k)
					for i := 0; i < k; i++ {
						key[i] = g[r+i][c : c+k]
					}
					blocks = append(blocks, rules[strings.Join(key, "/")])
				}
				for i := 0; i <= k; i++ {
					var sb strings.Builder
					for _, b := range blocks {
						sb.WriteString(b[i])
					}
					next = append(next, sb.String())
				}
			}
			g = next
		}
		return strings.Count(strings.Join(g, ""), "#")
	}
	fmt.Println(run(5))
	fmt.Println(run(18))
}
