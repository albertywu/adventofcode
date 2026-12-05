// Dijkstra with a heap from top-left to bottom-right; part 2 tiles the grid 5x5 with risk wrapping 9 -> 1.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strings"
)

type item struct{ d, y, x int }
type pq []item

func (p pq) Len() int            { return len(p) }
func (p pq) Less(i, j int) bool  { return p[i].d < p[j].d }
func (p pq) Swap(i, j int)       { p[i], p[j] = p[j], p[i] }
func (p *pq) Push(v interface{}) { *p = append(*p, v.(item)) }
func (p *pq) Pop() interface{} {
	old := *p
	v := old[len(old)-1]
	*p = old[:len(old)-1]
	return v
}

func lowestRisk(grid [][]int) int {
	h, w := len(grid), len(grid[0])
	dist := make([][]int, h)
	for i := range dist {
		dist[i] = make([]int, w)
		for j := range dist[i] {
			dist[i][j] = 1 << 60
		}
	}
	dist[0][0] = 0
	q := &pq{{0, 0, 0}}
	dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	for q.Len() > 0 {
		c := heap.Pop(q).(item)
		if c.y == h-1 && c.x == w-1 {
			return c.d
		}
		if c.d > dist[c.y][c.x] {
			continue
		}
		for _, d := range dirs {
			ny, nx := c.y+d[0], c.x+d[1]
			if ny >= 0 && ny < h && nx >= 0 && nx < w && c.d+grid[ny][nx] < dist[ny][nx] {
				dist[ny][nx] = c.d + grid[ny][nx]
				heap.Push(q, item{dist[ny][nx], ny, nx})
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
	lines := strings.Fields(string(data))
	h, w := len(lines), len(lines[0])
	grid := make([][]int, h)
	for y, l := range lines {
		grid[y] = make([]int, w)
		for x, c := range l {
			grid[y][x] = int(c - '0')
		}
	}
	big := make([][]int, 5*h)
	for y := range big {
		big[y] = make([]int, 5*w)
		for x := range big[y] {
			big[y][x] = (grid[y%h][x%w]+y/h+x/w-1)%9 + 1
		}
	}
	fmt.Println(lowestRisk(grid))
	fmt.Println(lowestRisk(big))
}
