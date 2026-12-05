// DP over prefixes: ways[i] = number of ways to tile design[:i]; part 1 counts ways > 0, part 2 sums ways.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	towels := strings.Split(parts[0], ", ")
	p1, p2 := 0, int64(0)
	for _, d := range strings.Split(parts[1], "\n") {
		w := make([]int64, len(d)+1)
		w[0] = 1
		for i := 1; i <= len(d); i++ {
			for _, t := range towels {
				if len(t) <= i && d[i-len(t):i] == t {
					w[i] += w[i-len(t)]
				}
			}
		}
		if w[len(d)] > 0 {
			p1++
		}
		p2 += w[len(d)]
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
