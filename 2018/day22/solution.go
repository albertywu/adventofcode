// Erosion levels computed on a dense grid. Part 1: sum of region types in the target rectangle.
// Part 2: A* over (x, y, tool); tool t is allowed in a region of type k iff t != k
// (0 = neither, 1 = torch, 2 = climbing gear; types 0 rocky, 1 wet, 2 narrow).
// The grid is capped at `cap`; any state outside costs >= cap to reach, so if the answer is
// <= cap the cap cannot have mattered, otherwise the cap is doubled and the search repeated.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strconv"
	"strings"
)

type item struct{ f, g, x, y, t int }
type pq []item

func (p pq) Len() int            { return len(p) }
func (p pq) Less(i, j int) bool  { return p[i].f < p[j].f }
func (p pq) Swap(i, j int)       { p[i], p[j] = p[j], p[i] }
func (p *pq) Push(v interface{}) { *p = append(*p, v.(item)) }
func (p *pq) Pop() interface{} {
	old := *p
	v := old[len(old)-1]
	*p = old[:len(old)-1]
	return v
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func build(depth, n, tx, ty int) [][]int {
	ero := make([][]int, n)
	typ := make([][]int, n)
	for y := 0; y < n; y++ {
		ero[y] = make([]int, n)
		typ[y] = make([]int, n)
		for x := 0; x < n; x++ {
			var gi int
			switch {
			case (x == 0 && y == 0) || (x == tx && y == ty):
				gi = 0
			case y == 0:
				gi = x * 16807
			case x == 0:
				gi = y * 48271
			default:
				gi = ero[y][x-1] * ero[y-1][x]
			}
			ero[y][x] = (gi + depth) % 20183
			typ[y][x] = ero[y][x] % 3
		}
	}
	return typ
}

func search(typ [][]int, n, tx, ty int) int {
	h := func(x, y, t int) int {
		v := abs(x-tx) + abs(y-ty)
		if t != 1 {
			v += 7
		}
		return v
	}
	best := make([]int, n*n*3)
	for i := range best {
		best[i] = 1 << 30
	}
	idx := func(x, y, t int) int { return (y*n+x)*3 + t }
	best[idx(0, 0, 1)] = 0
	q := &pq{{h(0, 0, 1), 0, 0, 0, 1}}
	dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	for q.Len() > 0 {
		it := heap.Pop(q).(item)
		x, y, t, g := it.x, it.y, it.t, it.g
		if x == tx && y == ty && t == 1 {
			return g
		}
		if best[idx(x, y, t)] < g {
			continue
		}
		nxt := []item{{0, g + 7, x, y, 3 - t - typ[y][x]}}
		for _, d := range dirs {
			nx, ny := x+d[0], y+d[1]
			if nx >= 0 && nx < n && ny >= 0 && ny < n && t != typ[ny][nx] {
				nxt = append(nxt, item{0, g + 1, nx, ny, t})
			}
		}
		for _, m := range nxt {
			if m.g < best[idx(m.x, m.y, m.t)] {
				best[idx(m.x, m.y, m.t)] = m.g
				heap.Push(q, item{m.g + h(m.x, m.y, m.t), m.g, m.x, m.y, m.t})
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
	f := strings.Fields(string(data))
	depth, _ := strconv.Atoi(f[1])
	xy := strings.Split(f[3], ",")
	tx, _ := strconv.Atoi(xy[0])
	ty, _ := strconv.Atoi(xy[1])
	cap := 2*max(tx, ty) + 10
	var typ [][]int
	var ans int
	for {
		typ = build(depth, cap+1, tx, ty)
		ans = search(typ, cap+1, tx, ty)
		if ans >= 0 && ans <= cap {
			break
		}
		cap *= 2
	}
	sum := 0
	for y := 0; y <= ty; y++ {
		for x := 0; x <= tx; x++ {
			sum += typ[y][x]
		}
	}
	fmt.Println(sum)
	fmt.Println(ans)
}
