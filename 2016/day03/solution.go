// Count valid triangles (two shorter sides sum > longest): by rows, then by vertical triples of columns.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func ok(t ...int) bool {
	sort.Ints(t)
	return t[0]+t[1] > t[2]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var rows [][]int
	for _, l := range strings.Split(string(data), "\n") {
		f := strings.Fields(l)
		if len(f) == 0 {
			continue
		}
		var r []int
		for _, s := range f {
			n, _ := strconv.Atoi(s)
			r = append(r, n)
		}
		rows = append(rows, r)
	}
	p1, p2 := 0, 0
	for _, r := range rows {
		if ok(r[0], r[1], r[2]) {
			p1++
		}
	}
	for i := 0; i+2 < len(rows); i += 3 {
		for c := 0; c < 3; c++ {
			if ok(rows[i][c], rows[i+1][c], rows[i+2][c]) {
				p2++
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
