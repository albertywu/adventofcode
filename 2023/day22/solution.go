// Day 22: drop bricks in z order onto a height map, record who supports whom. Part 1: bricks nobody depends on solely; part 2: chain-reaction size per brick.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

type brick struct{ z1, z2, xa, xb, ya, yb int }
type cell struct{ h, id int }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var bricks []brick
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		var x1, y1, z1, x2, y2, z2 int
		fmt.Sscanf(line, "%d,%d,%d~%d,%d,%d", &x1, &y1, &z1, &x2, &y2, &z2)
		bricks = append(bricks, brick{min(z1, z2), max(z1, z2), min(x1, x2), max(x1, x2), min(y1, y2), max(y1, y2)})
	}
	sort.Slice(bricks, func(i, j int) bool { return bricks[i].z1 < bricks[j].z1 })
	n := len(bricks)
	top := map[[2]int]cell{}
	below := make([]map[int]bool, n)
	above := make([]map[int]bool, n)
	for i := range bricks {
		below[i], above[i] = map[int]bool{}, map[int]bool{}
	}
	for i, b := range bricks {
		rest := 0
		for x := b.xa; x <= b.xb; x++ {
			for y := b.ya; y <= b.yb; y++ {
				rest = max(rest, top[[2]int{x, y}].h)
			}
		}
		for x := b.xa; x <= b.xb; x++ {
			for y := b.ya; y <= b.yb; y++ {
				c, ok := top[[2]int{x, y}]
				if ok && c.h == rest {
					below[i][c.id] = true
					above[c.id][i] = true
				}
				top[[2]int{x, y}] = cell{rest + b.z2 - b.z1 + 1, i}
			}
		}
	}
	p1 := 0
	for i := 0; i < n; i++ {
		ok := true
		for j := range above[i] {
			if len(below[j]) <= 1 {
				ok = false
			}
		}
		if ok {
			p1++
		}
	}
	fmt.Println(p1)
	total := 0
	for i := 0; i < n; i++ {
		fallen := map[int]bool{i: true}
		queue := []int{i}
		for len(queue) > 0 {
			cur := queue[len(queue)-1]
			queue = queue[:len(queue)-1]
			for j := range above[cur] {
				if fallen[j] {
					continue
				}
				all := true
				for b := range below[j] {
					if !fallen[b] {
						all = false
					}
				}
				if all {
					fallen[j] = true
					queue = append(queue, j)
				}
			}
		}
		total += len(fallen) - 1
	}
	fmt.Println(total)
}
