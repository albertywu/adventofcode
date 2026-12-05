// Simulate carts tick by tick in (row, col) order; crashed carts are removed immediately.
// Part 1: first crash position; part 2: position of the last surviving cart after its tick.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

type cart struct {
	r, c, d, t int
	dead       bool
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var grid [][]byte
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			grid = append(grid, []byte(l))
		}
	}
	dr := []int{-1, 0, 1, 0}
	dc := []int{0, 1, 0, -1}
	var carts []*cart
	for r, row := range grid {
		for c, ch := range row {
			if d := strings.IndexByte("^>v<", ch); d >= 0 {
				carts = append(carts, &cart{r: r, c: c, d: d})
				if d%2 == 1 {
					row[c] = '-'
				} else {
					row[c] = '|'
				}
			}
		}
	}
	first := ""
	slash := []int{1, 0, 3, 2}
	back := []int{3, 2, 1, 0}
	turn := []int{3, 0, 1}
	for len(carts) > 1 {
		sort.Slice(carts, func(i, j int) bool {
			if carts[i].r != carts[j].r {
				return carts[i].r < carts[j].r
			}
			return carts[i].c < carts[j].c
		})
		for _, k := range carts {
			if k.dead {
				continue
			}
			k.r += dr[k.d]
			k.c += dc[k.d]
			switch grid[k.r][k.c] {
			case '/':
				k.d = slash[k.d]
			case '\\':
				k.d = back[k.d]
			case '+':
				k.d = (k.d + turn[k.t%3]) % 4
				k.t++
			}
			for _, o := range carts {
				if o != k && !o.dead && o.r == k.r && o.c == k.c {
					o.dead, k.dead = true, true
					if first == "" {
						first = fmt.Sprintf("%d,%d", k.c, k.r)
					}
					break
				}
			}
		}
		var alive []*cart
		for _, k := range carts {
			if !k.dead {
				alive = append(alive, k)
			}
		}
		carts = alive
	}
	fmt.Println(first)
	fmt.Printf("%d,%d\n", carts[0].c, carts[0].r)
}
