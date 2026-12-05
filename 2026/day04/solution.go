// Day 4: smallest period p such that, within each residue class mod p, all non-'?' characters agree.
// Part 1 sums the period of every line; part 2 takes the period of all lines joined.
package main

import (
	"fmt"
	"os"
	"strings"
)

func period(s string) int {
	n := len(s)
	for p := 1; p <= n; p++ {
		seen := make([]byte, p)
		ok := true
		for i := 0; i < n && ok; i++ {
			if s[i] == '?' {
				continue
			}
			k := i % p
			if seen[k] == 0 {
				seen[k] = s[i]
			} else if seen[k] != s[i] {
				ok = false
			}
		}
		if ok {
			return p
		}
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	lines := strings.Fields(string(data))
	sum := 0
	for _, l := range lines {
		sum += period(l)
	}
	fmt.Println(sum)
	fmt.Println(period(strings.Join(lines, "")))
}
