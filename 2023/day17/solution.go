// Day 17: Dijkstra over (row, col, axis of last move); each step turns 90 degrees and slides lo..hi cells.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strings"
)

type item struct{ cost, r, c, ax int }
type PQ []item

func (p PQ) Len() int            { return len(p) }
func (p PQ) Less(i, j int) bool  { return p[i].cost < p[j].cost }
func (p PQ) Swap(i, j int)       { p[i], p[j] = p[j], p[i] }
func (p *PQ) Push(x interface{}) { *p = append(*p, x.(item)) }
func (p *PQ) Pop() interface{} {
	old := *p
	x := old[len(old)-1]
	*p = old[:len(old)-1]
	return x
}

var grid [][]int
var H, W int

func solve(lo, hi int) int {
	done := make([]bool, H*W*2)
	pq := &PQ{{0, 0, 0, 0}, {0, 0, 0, 1}} // axis: 0 vertical, 1 horizontal
	heap.Init(pq)
	for pq.Len() > 0 {
		it := heap.Pop(pq).(item)
		key := (it.r*W+it.c)*2 + it.ax
		if done[key] {
			continue
		}
		done[key] = true
		if it.r == H-1 && it.c == W-1 {
			return it.cost
		}
		for _, sign := range []int{-1, 1} {
			cost := it.cost
			for k := 1; k <= hi; k++ {
				nr, nc := it.r, it.c
				if it.ax == 0 {
					nc += sign * k
				} else {
					nr += sign * k
				}
				if nr < 0 || nr >= H || nc < 0 || nc >= W {
					break
				}
				cost += grid[nr][nc]
				if k >= lo && !done[(nr*W+nc)*2+1-it.ax] {
					heap.Push(pq, item{cost, nr, nc, 1 - it.ax})
				}
			}
		}
	}
	return -1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Fields(string(data)) {
		row := make([]int, len(l))
		for i, ch := range l {
			row[i] = int(ch - '0')
		}
		grid = append(grid, row)
	}
	H, W = len(grid), len(grid[0])
	fmt.Println(solve(1, 3))
	fmt.Println(solve(4, 10))
}
