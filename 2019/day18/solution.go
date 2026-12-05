// Day 18: reduce the maze to a graph of starts + keys (BFS gives distance and doors on the way), then Dijkstra
// over (robot positions, collected keys). Part 2 splits the vault into four quadrants around the start.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"sort"
	"strings"
)

type edge struct{ key, dist, need int }
type item struct {
	d     int
	state uint64
}
type pq []item

func (h pq) Len() int            { return len(h) }
func (h pq) Less(i, j int) bool  { return h[i].d < h[j].d }
func (h pq) Swap(i, j int)       { h[i], h[j] = h[j], h[i] }
func (h *pq) Push(x interface{}) { *h = append(*h, x.(item)) }
func (h *pq) Pop() interface{} {
	o := *h
	x := o[len(o)-1]
	*h = o[:len(o)-1]
	return x
}

func solve(grid []string) int {
	H, W := len(grid), len(grid[0])
	type pt struct{ x, y int }
	var starts []pt
	keyPos := map[byte]pt{}
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			c := grid[y][x]
			if c == '@' {
				starts = append(starts, pt{x, y})
			} else if c >= 'a' && c <= 'z' {
				keyPos[c] = pt{x, y}
			}
		}
	}
	var names []byte
	for k := range keyPos {
		names = append(names, k)
	}
	sort.Slice(names, func(i, j int) bool { return names[i] < names[j] })
	idx := map[byte]int{}
	for i, k := range names {
		idx[k] = i
	}
	R, K := len(starts), len(names)
	sources := append([]pt{}, starts...)
	for _, k := range names {
		sources = append(sources, keyPos[k])
	}
	edges := func(src pt) []edge {
		type info struct{ d, need int }
		seen := map[pt]info{src: {0, 0}}
		q := []pt{src}
		var out []edge
		for h := 0; h < len(q); h++ {
			p := q[h]
			in := seen[p]
			c := grid[p.y][p.x]
			if h > 0 && c >= 'a' && c <= 'z' {
				out = append(out, edge{idx[c], in.d, in.need})
			}
			for _, dd := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				n := pt{p.x + dd[0], p.y + dd[1]}
				ch := grid[n.y][n.x]
				if _, ok := seen[n]; ok || ch == '#' {
					continue
				}
				need := in.need
				if ch >= 'A' && ch <= 'Z' {
					if i, ok := idx[ch+32]; ok {
						need |= 1 << i
					}
				}
				seen[n] = info{in.d + 1, need}
				q = append(q, n)
			}
		}
		return out
	}
	graph := make([][]edge, len(sources))
	for i, s := range sources {
		graph[i] = edges(s)
	}
	full := 1<<K - 1
	// state = mask | positions packed 5 bits each above the mask
	pack := func(pos []int, mask int) uint64 {
		v := uint64(mask)
		for i, p := range pos {
			v |= uint64(p) << (uint(K) + 5*uint(i))
		}
		return v
	}
	unpack := func(s uint64) ([]int, int) {
		pos := make([]int, R)
		for i := range pos {
			pos[i] = int(s >> (uint(K) + 5*uint(i)) & 31)
		}
		return pos, int(s & uint64(full))
	}
	startPos := make([]int, R)
	for i := range startPos {
		startPos[i] = i
	}
	s0 := pack(startPos, 0)
	best := map[uint64]int{s0: 0}
	h := &pq{{0, s0}}
	for h.Len() > 0 {
		it := heap.Pop(h).(item)
		if best[it.state] != it.d {
			continue
		}
		pos, mask := unpack(it.state)
		if mask == full {
			return it.d
		}
		for i, p := range pos {
			for _, e := range graph[p] {
				if mask>>e.key&1 == 1 || e.need&^mask != 0 {
					continue
				}
				np := append([]int{}, pos...)
				np[i] = R + e.key
				ns := pack(np, mask|1<<e.key)
				nd := it.d + e.dist
				if old, ok := best[ns]; !ok || nd < old {
					best[ns] = nd
					heap.Push(h, item{nd, ns})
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
	grid := strings.Split(strings.TrimSpace(string(data)), "\n")
	fmt.Println(solve(grid))
	sx, sy := 0, 0
	for y, row := range grid {
		if x := strings.IndexByte(row, '@'); x >= 0 {
			sx, sy = x, y
		}
	}
	rows := make([][]byte, len(grid))
	for i, r := range grid {
		rows[i] = []byte(r)
	}
	patch := []string{"@#@", "###", "@#@"}
	for dy := 0; dy < 3; dy++ {
		for dx := 0; dx < 3; dx++ {
			rows[sy-1+dy][sx-1+dx] = patch[dy][dx]
		}
	}
	g2 := make([]string, len(rows))
	for i, r := range rows {
		g2[i] = string(r)
	}
	fmt.Println(solve(g2))
}
