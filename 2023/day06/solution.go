// Day 6: count hold times h in [0,T] with h*(T-h) > D. Part 2 treats the rows as single concatenated numbers.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func ways(t, d int) int {
	c := 0
	for h := 0; h <= t; h++ {
		if h*(t-h) > d {
			c++
		}
	}
	return c
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	ts := strings.Fields(strings.Split(lines[0], ":")[1])
	ds := strings.Fields(strings.Split(lines[1], ":")[1])
	p1 := 1
	for i := range ts {
		t, _ := strconv.Atoi(ts[i])
		d, _ := strconv.Atoi(ds[i])
		p1 *= ways(t, d)
	}
	T, _ := strconv.Atoi(strings.Join(ts, ""))
	D, _ := strconv.Atoi(strings.Join(ds, ""))
	fmt.Println(p1)
	fmt.Println(ways(T, D))
}
