// Dijkstra over burrow states (hallway + 4 room stacks). Moves: room top -> hallway stop, or hallway -> its own room
// (only when that room holds no strangers); entering a room is always taken greedily since it is never worse.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strings"
)

var cost = [4]int{1, 10, 100, 1000}
var doors = [4]int{2, 4, 6, 8}
var stops = []int{0, 1, 3, 5, 7, 9, 10}

// state is comparable so it can key a map; unused room slots stay zero.
type state struct {
	hall  [11]int8 // -1 empty
	rooms [4][4]int8
	n     [4]int8 // stack sizes, rooms listed bottom -> top
}

type item struct {
	c int
	s state
}
type pq []item

func (p pq) Len() int            { return len(p) }
func (p pq) Less(i, j int) bool  { return p[i].c < p[j].c }
func (p pq) Swap(i, j int)       { p[i], p[j] = p[j], p[i] }
func (p *pq) Push(v interface{}) { *p = append(*p, v.(item)) }
func (p *pq) Pop() interface{} {
	old := *p
	v := old[len(old)-1]
	*p = old[:len(old)-1]
	return v
}

func solve(start state, depth int) int {
	best := map[state]int{start: 0}
	q := &pq{{0, start}}
	for q.Len() > 0 {
		cur := heap.Pop(q).(item)
		c, s := cur.c, cur.s
		if best[s] < c {
			continue
		}
		done := true
		for r := 0; r < 4; r++ {
			if int(s.n[r]) != depth {
				done = false
			}
			for k := 0; k < int(s.n[r]); k++ {
				if int(s.rooms[r][k]) != r {
					done = false
				}
			}
		}
		if done {
			return c
		}
		var nxt []item
		entered := false
		for i := 0; i < 11 && !entered; i++ {
			t := int(s.hall[i])
			if t < 0 {
				continue
			}
			ok := true
			for k := 0; k < int(s.n[t]); k++ {
				if int(s.rooms[t][k]) != t {
					ok = false
				}
			}
			if !ok {
				continue
			}
			lo, hi := min(i, doors[t]), max(i, doors[t])
			for k := lo; k <= hi; k++ {
				if k != i && s.hall[k] >= 0 {
					ok = false
				}
			}
			if !ok {
				continue
			}
			ns := s
			ns.hall[i] = -1
			ns.rooms[t][ns.n[t]] = int8(t)
			ns.n[t]++
			nxt = append(nxt, item{c + (hi-lo+depth-int(s.n[t]))*cost[t], ns})
			entered = true
		}
		if !entered {
			for r := 0; r < 4; r++ {
				n := int(s.n[r])
				if n == 0 {
					continue
				}
				mixed := false
				for k := 0; k < n; k++ {
					if int(s.rooms[r][k]) != r {
						mixed = true
					}
				}
				if !mixed {
					continue
				}
				t := s.rooms[r][n-1]
				for _, j := range stops {
					lo, hi := min(j, doors[r]), max(j, doors[r])
					ok := true
					for k := lo; k <= hi; k++ {
						if s.hall[k] >= 0 {
							ok = false
						}
					}
					if !ok {
						continue
					}
					ns := s
					ns.hall[j] = t
					ns.rooms[r][n-1] = 0
					ns.n[r]--
					nxt = append(nxt, item{c + (hi-lo+depth-n+1)*cost[t], ns})
				}
			}
		}
		for _, it := range nxt {
			if b, ok := best[it.s]; !ok || it.c < b {
				best[it.s] = it.c
				heap.Push(q, it)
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
	lines := strings.Split(string(data), "\n")
	var rows [2][4]int8
	for n := 0; n < 2; n++ {
		for i, x := range doors {
			rows[n][i] = int8(lines[2+n][x+1] - 'A')
		}
	}
	extra := [4][2]int8{{3, 3}, {2, 1}, {1, 0}, {0, 2}}
	var s2, s4 state
	for i := range s2.hall {
		s2.hall[i] = -1
		s4.hall[i] = -1
	}
	for i := 0; i < 4; i++ {
		s2.rooms[i][0], s2.rooms[i][1], s2.n[i] = rows[1][i], rows[0][i], 2
		s4.rooms[i] = [4]int8{rows[1][i], extra[i][1], extra[i][0], rows[0][i]}
		s4.n[i] = 4
	}
	fmt.Println(solve(s2, 2))
	fmt.Println(solve(s4, 4))
}
