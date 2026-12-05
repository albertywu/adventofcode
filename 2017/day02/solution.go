// Part 1: sum of (max-min) per row. Part 2: sum of a/b for the unique pair in each row where b divides a.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(b), "\n") {
		var r []int
		for _, f := range strings.Fields(line) {
			v, _ := strconv.Atoi(f)
			r = append(r, v)
		}
		if len(r) == 0 {
			continue
		}
		lo, hi := r[0], r[0]
		for _, a := range r {
			lo, hi = min(lo, a), max(hi, a)
			for _, c := range r {
				if a != c && a%c == 0 {
					p2 += a / c
				}
			}
		}
		p1 += hi - lo
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
