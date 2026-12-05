// Track counts of adjacent pairs instead of the polymer; each step maps pair AB -> AC and CB.
package main

import (
	"fmt"
	"os"
	"strings"
)

func solve(template string, rules map[string]byte, steps int) int64 {
	pairs := map[string]int64{}
	for i := 0; i+1 < len(template); i++ {
		pairs[template[i:i+2]]++
	}
	for s := 0; s < steps; s++ {
		next := map[string]int64{}
		for p, n := range pairs {
			c := rules[p]
			next[string([]byte{p[0], c})] += n
			next[string([]byte{c, p[1]})] += n
		}
		pairs = next
	}
	letters := map[byte]int64{}
	for p, n := range pairs {
		letters[p[0]] += n
	}
	letters[template[len(template)-1]]++
	var lo, hi int64 = -1, 0
	for _, n := range letters {
		if n > hi {
			hi = n
		}
		if lo < 0 || n < lo {
			lo = n
		}
	}
	return hi - lo
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	rules := map[string]byte{}
	for _, l := range strings.Split(parts[1], "\n") {
		f := strings.Split(l, " -> ")
		rules[f[0]] = f[1][0]
	}
	fmt.Println(solve(parts[0], rules, 10))
	fmt.Println(solve(parts[0], rules, 40))
}
