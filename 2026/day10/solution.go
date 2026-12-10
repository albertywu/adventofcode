// Each robot lives in its own walled-off section of the region, with its own shelter.
// Part 1: robots move independently, so the answer per region is a min-cost assignment of
// robots to shelters by maze distance (bitmask DP).
// Part 2: one broadcast moves every robot, so search the joint state (one cell per robot)
// with A*. The heuristic is the largest exact broadcast distance of any 3 robots (or all
// of them, if fewer): a reverse BFS over those robots' joint states. It never
// overestimates, because the full group needs at least as many instructions as any subset.
package main

import (
	"container/heap"
	"fmt"
	"math"
	"os"
	"sort"
	"strings"
)

var dirs = [4][2]int{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

const subset = 3

type pt struct{ r, c int }

func bfs(g []string, s pt) map[pt]int {
	dist := map[pt]int{s: 0}
	q := []pt{s}
	for i := 0; i < len(q); i++ {
		p := q[i]
		for _, d := range dirs {
			n := pt{p.r + d[0], p.c + d[1]}
			if n.r >= 0 && n.r < len(g) && n.c >= 0 && n.c < len(g[0]) && g[n.r][n.c] != '#' {
				if _, ok := dist[n]; !ok {
					dist[n] = dist[p] + 1
					q = append(q, n)
				}
			}
		}
	}
	return dist
}

func find(g []string, ch byte) []pt {
	var out []pt
	for r, row := range g {
		for c := 0; c < len(row); c++ {
			if row[c] == ch {
				out = append(out, pt{r, c})
			}
		}
	}
	return out
}

// assignmentCost is the fewest single-robot instructions: min-cost robot -> shelter assignment.
func assignmentCost(g []string) int64 {
	shelters := find(g, 'S')
	dp := map[int]int64{0: 0}
	for _, rb := range find(g, '@') {
		dist := bfs(g, rb)
		nxt := map[int]int64{}
		for mask, v := range dp {
			for j, s := range shelters {
				dj, ok := dist[s]
				if !ok || mask>>j&1 == 1 {
					continue
				}
				m := mask | 1<<j
				if old, seen := nxt[m]; !seen || v+int64(dj) < old {
					nxt[m] = v + int64(dj)
				}
			}
		}
		dp = nxt
	}
	best := int64(math.MaxInt64)
	for _, v := range dp {
		if v < best {
			best = v
		}
	}
	return best
}

type section struct {
	start, shelter, size int
	trans                [][4]int
}

// sections returns, per robot, its section with cells numbered from 0.
func sections(g []string) []section {
	var out []section
	for _, rb := range find(g, '@') {
		var cells []pt
		for p := range bfs(g, rb) {
			cells = append(cells, p)
		}
		sort.Slice(cells, func(a, b int) bool {
			return cells[a].r < cells[b].r || (cells[a].r == cells[b].r && cells[a].c < cells[b].c)
		})
		idx := map[pt]int{}
		for i, p := range cells {
			idx[p] = i
		}
		s := section{start: idx[rb], shelter: -1, size: len(cells), trans: make([][4]int, len(cells))}
		for i, p := range cells {
			for d, dd := range dirs {
				if j, ok := idx[pt{p.r + dd[0], p.c + dd[1]}]; ok {
					s.trans[i][d] = j
				} else {
					s.trans[i][d] = i
				}
			}
			if g[p.r][p.c] == 'S' {
				if s.shelter >= 0 {
					panic("expected one shelter per robot section")
				}
				s.shelter = i
			}
		}
		out = append(out, s)
	}
	return out
}

func encode(values, sizes []int) int64 {
	var v int64
	for i, x := range values {
		v = v*int64(sizes[i]) + int64(x)
	}
	return v
}

func combinations(n, k int) [][]int {
	var out [][]int
	var rec func(start int, cur []int)
	rec = func(start int, cur []int) {
		if len(cur) == k {
			out = append(out, append([]int(nil), cur...))
			return
		}
		for i := start; i < n; i++ {
			rec(i+1, append(cur, i))
		}
	}
	rec(0, nil)
	return out
}

type table struct {
	sub, sizes []int
	dist       []int32
}

// subsetTable is the exact broadcast distance to the goal for every joint state of the robots in sub.
func subsetTable(secs []section, sub []int) table {
	sizes := make([]int, len(sub))
	n := 1
	for i, k := range sub {
		sizes[i] = secs[k].size
		n *= sizes[i]
	}
	preds := make([][]int32, n)
	state, moved := make([]int, len(sub)), make([]int, len(sub))
	for v := 0; v < n; v++ {
		rest := v
		for i := len(sizes) - 1; i >= 0; i-- {
			state[i] = rest % sizes[i]
			rest /= sizes[i]
		}
		for d := 0; d < 4; d++ {
			for i, k := range sub {
				moved[i] = secs[k].trans[state[i]][d]
			}
			to := encode(moved, sizes)
			preds[to] = append(preds[to], int32(v))
		}
	}
	dist := make([]int32, n)
	for i := range dist {
		dist[i] = -1
	}
	for i, k := range sub {
		moved[i] = secs[k].shelter
	}
	goal := int32(encode(moved, sizes))
	dist[goal] = 0
	q := []int32{goal}
	for i := 0; i < len(q); i++ {
		for _, u := range preds[q[i]] {
			if dist[u] < 0 {
				dist[u] = dist[q[i]] + 1
				q = append(q, u)
			}
		}
	}
	return table{sub, sizes, dist}
}

type item struct {
	f, g  int
	state []int
}
type pqueue []item

func (p pqueue) Len() int            { return len(p) }
func (p pqueue) Less(a, b int) bool  { return p[a].f < p[b].f }
func (p pqueue) Swap(a, b int)       { p[a], p[b] = p[b], p[a] }
func (p *pqueue) Push(x interface{}) { *p = append(*p, x.(item)) }
func (p *pqueue) Pop() interface{} {
	old := *p
	x := old[len(old)-1]
	*p = old[:len(old)-1]
	return x
}

// broadcastCost is the fewest broadcast instructions: A* over joint robot positions.
func broadcastCost(g []string) int64 {
	secs := sections(g)
	k := len(secs)
	sizes := make([]int, k)
	total := 1.0
	for i, s := range secs {
		sizes[i] = s.size
		total *= float64(s.size)
	}
	if total >= math.Pow(2, 63) {
		panic("joint state does not fit in 64 bits")
	}
	m := subset
	if k < m {
		m = k
	}
	var tables []table
	for _, sub := range combinations(k, m) {
		tables = append(tables, subsetTable(secs, sub))
	}
	const unreachable = 1 << 30
	tmp := make([]int, m)
	h := func(state []int) int {
		best := 0
		for _, t := range tables {
			for i, s := range t.sub {
				tmp[i] = state[s]
			}
			d := int(t.dist[encode(tmp, t.sizes)])
			if d < 0 {
				d = unreachable
			}
			if d > best {
				best = d
			}
		}
		return best
	}
	start, goal := make([]int, k), make([]int, k)
	for i, s := range secs {
		start[i], goal[i] = s.start, s.shelter
	}
	goalKey := encode(goal, sizes)
	bestG := map[int64]int{encode(start, sizes): 0}
	pq := &pqueue{{h(start), 0, start}}
	for pq.Len() > 0 {
		it := heap.Pop(pq).(item)
		key := encode(it.state, sizes)
		if bestG[key] != it.g {
			continue
		}
		if key == goalKey {
			return int64(it.g)
		}
		for d := 0; d < 4; d++ {
			nxt := make([]int, k)
			for i, x := range it.state {
				nxt[i] = secs[i].trans[x][d]
			}
			nk := encode(nxt, sizes)
			if old, ok := bestG[nk]; !ok || it.g+1 < old {
				bestG[nk] = it.g + 1
				heap.Push(pq, item{it.g + 1 + h(nxt), it.g + 1, nxt})
			}
		}
	}
	panic("robots can never all be sheltered")
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	p1, p2 := int64(1), int64(1)
	for _, block := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		g := strings.Split(block, "\n")
		p1 *= assignmentCost(g)
		p2 *= broadcastCost(g)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
