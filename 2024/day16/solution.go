// Dijkstra over (cell, direction) states from S and, on the reversed graph, from E.
// Part 2 counts tiles whose forward + backward distance sums to the best score.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strings"
)

type item struct{ c, y, x, d int }
type pq []item

func (p pq) Len() int            { return len(p) }
func (p pq) Less(i, j int) bool  { return p[i].c < p[j].c }
func (p pq) Swap(i, j int)       { p[i], p[j] = p[j], p[i] }
func (p *pq) Push(v interface{}) { *p = append(*p, v.(item)) }
func (p *pq) Pop() interface{} {
	o := *p
	v := o[len(o)-1]
	*p = o[:len(o)-1]
	return v
}

var g []string
var W int
var dirs = [4][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}}

func dijkstra(starts []item, reverse bool) map[int]int {
	dist := map[int]int{}
	q := &pq{}
	for _, s := range starts {
		heap.Push(q, s)
	}
	for q.Len() > 0 {
		it := heap.Pop(q).(item)
		k := (it.y*W+it.x)*4 + it.d
		if _, ok := dist[k]; ok {
			continue
		}
		dist[k] = it.c
		dy, dx := dirs[it.d][0], dirs[it.d][1]
		if reverse {
			dy, dx = -dy, -dx
		}
		ny, nx := it.y+dy, it.x+dx
		if g[ny][nx] != '#' {
			heap.Push(q, item{it.c + 1, ny, nx, it.d})
		}
		heap.Push(q, item{it.c + 1000, it.y, it.x, (it.d + 1) % 4})
		heap.Push(q, item{it.c + 1000, it.y, it.x, (it.d + 3) % 4})
	}
	return dist
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g = strings.Fields(string(data))
	W = len(g[0])
	var sy, sx, ey, ex int
	for y, row := range g {
		for x, ch := range row {
			if ch == 'S' {
				sy, sx = y, x
			} else if ch == 'E' {
				ey, ex = y, x
			}
		}
	}
	fwd := dijkstra([]item{{0, sy, sx, 0}}, false)
	best := 1 << 60
	for d := 0; d < 4; d++ {
		if c, ok := fwd[(ey*W+ex)*4+d]; ok && c < best {
			best = c
		}
	}
	var ends []item
	for d := 0; d < 4; d++ {
		ends = append(ends, item{0, ey, ex, d})
	}
	bwd := dijkstra(ends, true)
	tiles := map[int]bool{}
	for k, c := range fwd {
		if b, ok := bwd[k]; ok && c+b == best {
			tiles[k/4] = true
		}
	}
	fmt.Println(best)
	fmt.Println(len(tiles))
}
