// Day 2: per box (l,w,h): paper = surface + smallest face; ribbon = smallest face perimeter + volume.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	paper, ribbon := 0, 0
	for _, line := range strings.Split(string(b), "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		var d []int
		for _, p := range strings.Split(line, "x") {
			n, _ := strconv.Atoi(p)
			d = append(d, n)
		}
		sort.Ints(d)
		a, bb, c := d[0], d[1], d[2]
		paper += 2*(a*bb+bb*c+a*c) + a*bb
		ribbon += 2*(a+bb) + a*bb*c
	}
	fmt.Println(paper)
	fmt.Println(ribbon)
}
