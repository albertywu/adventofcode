// Day 25: convert SNAFU (balanced base 5, digits = - 0 1 2) to ints, sum, and convert the total back. Part 2 is the free star.
package main

import (
	"fmt"
	"os"
	"strings"
)

func fromSnafu(s string) int64 {
	var n int64
	for _, ch := range s {
		n = n*5 + int64(strings.IndexRune("=-012", ch)-2)
	}
	return n
}

func toSnafu(n int64) string {
	out := ""
	for n > 0 {
		out = string("=-012"[(n+2)%5]) + out
		n = (n + 2) / 5
	}
	if out == "" {
		return "0"
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var total int64
	for _, l := range strings.Split(string(data), "\n") {
		if l = strings.TrimSpace(l); l != "" {
			total += fromSnafu(l)
		}
	}
	fmt.Println(toSnafu(total))
	fmt.Println("*")
}
