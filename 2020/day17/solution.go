// Sparse Conway cubes: coordinates packed in one integer (6 bits each); count neighbours of active cells.
package main

import (
	"fmt"
	"os"
	"strings"
)

func run(grid []string, dim int) int {
	const off = 16
	pow := make([]int64, dim)
	pow[0] = 1
	for i := 1; i < dim; i++ {
		pow[i] = pow[i-1] * 64
	}
	var base int64
	for i := 0; i < dim; i++ {
		base += off * pow[i]
	}
	active := map[int64]bool{}
	for y, row := range grid {
		for x, c := range row {
			if c == '#' {
				active[base+int64(x)+int64(y)*64] = true
			}
		}
	}
	var deltas []int64
	var gen func(i int, acc int64)
	gen = func(i int, acc int64) {
		if i == dim {
			if acc != 0 {
				deltas = append(deltas, acc)
			}
			return
		}
		for d := int64(-1); d <= 1; d++ {
			gen(i+1, acc+d*pow[i])
		}
	}
	gen(0, 0)
	for it := 0; it < 6; it++ {
		cnt := map[int64]int{}
		for p := range active {
			for _, d := range deltas {
				cnt[p+d]++
			}
		}
		next := map[int64]bool{}
		for p, n := range cnt {
			if n == 3 || (n == 2 && active[p]) {
				next[p] = true
			}
		}
		active = next
	}
	return len(active)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	grid := strings.Fields(string(data))
	fmt.Println(run(grid, 3))
	fmt.Println(run(grid, 4))
}
