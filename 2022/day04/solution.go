// Pairs "a-b,c-d": p1 counts fully-contained ranges, p2 counts any overlap.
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
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" {
			continue
		}
		var a, b, c, d int
		fmt.Sscanf(line, "%d-%d,%d-%d", &a, &b, &c, &d)
		if (a <= c && d <= b) || (c <= a && b <= d) {
			p1++
		}
		if a <= d && c <= b {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
