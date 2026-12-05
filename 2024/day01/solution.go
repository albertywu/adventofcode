// Day 1: sort both columns and pair them (part 1); weight left values by occurrences in right (part 2).
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	var a, b []int
	for _, l := range strings.Split(string(data), "\n") {
		var x, y int
		if n, _ := fmt.Sscan(l, &x, &y); n == 2 {
			a = append(a, x)
			b = append(b, y)
		}
	}
	sort.Ints(a)
	sort.Ints(b)
	c := map[int]int{}
	for _, y := range b {
		c[y]++
	}
	p1, p2 := 0, 0
	for i, x := range a {
		d := x - b[i]
		if d < 0 {
			d = -d
		}
		p1 += d
		p2 += x * c[x]
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
