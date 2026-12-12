// The workshop is self-similar: a block of level k is a template grid of level k-1
// blocks, and a level-0 block is a mundane room with one doorway in the middle of each side.
// In this input, along every side of every template only the middle sub-block's outward
// doorway connects to anything inside its block, so every block behaves like a room with
// four central doorways. Summarise a block by the 4x4 shortest distances between its
// doorways (Dijkstra over the template grid of sub-block summaries, 1 step between
// neighbouring blocks) and build up level by level. The workshop is room T after 8
// expansions plus the mundane step: level 9. Day 12 part 2 is the free final star.
package main

import (
	"container/heap"
	"fmt"
	"math"
	"os"
	"regexp"
	"strings"
)

const (
	levels = 9
	inf    = math.MaxInt64 / 4
)

// Sides in order U, L, D, R.
var step = [4][3]int{{-1, 0, 2}, {0, -1, 3}, {1, 0, 0}, {0, 1, 1}} // dr, dc, opposite side

type room struct{ template, mundane []string }
type summary [4][4]int64

func parse(path string) map[byte]room {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	text := string(data)
	header := regexp.MustCompile(`Room "(.)":\n\n`)
	locs := header.FindAllStringSubmatchIndex(text, -1)
	rooms := map[byte]room{}
	for i, loc := range locs {
		end := len(text)
		if i+1 < len(locs) {
			end = locs[i+1][0]
		}
		blocks := strings.Split(strings.TrimSpace(text[loc[1]:end]), "\n\n")
		rooms[text[loc[2]]] = room{strings.Split(blocks[0], "\n"), strings.Split(blocks[1], "\n")}
	}
	return rooms
}

func sideCell(n, side, i int) (int, int) {
	switch side {
	case 0:
		return 0, i
	case 1:
		return i, 0
	case 2:
		return n - 1, i
	}
	return i, n - 1
}

// mundaneSummary is the 4x4 doorway distances inside one mundane room (BFS from each doorway).
func mundaneSummary(g []string) summary {
	n := len(g)
	var door [4][2]int
	for s := 0; s < 4; s++ {
		count := 0
		for i := 0; i < n; i++ {
			if r, c := sideCell(n, s, i); g[r][c] == '.' {
				door[s] = [2]int{r, c}
				count++
			}
		}
		if count != 1 {
			panic("expected one doorway per side")
		}
	}
	var out summary
	for a := 0; a < 4; a++ {
		dist := map[[2]int]int64{door[a]: 0}
		q := [][2]int{door[a]}
		for i := 0; i < len(q); i++ {
			p := q[i]
			for _, st := range step {
				nr, nc := p[0]+st[0], p[1]+st[1]
				if nr >= 0 && nr < n && nc >= 0 && nc < n && g[nr][nc] == '.' {
					if _, ok := dist[[2]int{nr, nc}]; !ok {
						dist[[2]int{nr, nc}] = dist[p] + 1
						q = append(q, [2]int{nr, nc})
					}
				}
			}
		}
		for b := 0; b < 4; b++ {
			if d, ok := dist[door[b]]; ok {
				out[a][b] = d
			} else {
				out[a][b] = inf
			}
		}
	}
	return out
}

func live(s summary, side int) bool {
	for b := 0; b < 4; b++ {
		if b != side && s[side][b] < inf {
			return true
		}
	}
	return false
}

type node struct{ r, c, s int }
type entry struct {
	d int64
	v node
}
type pq []entry

func (p pq) Len() int            { return len(p) }
func (p pq) Less(a, b int) bool  { return p[a].d < p[b].d }
func (p pq) Swap(a, b int)       { p[a], p[b] = p[b], p[a] }
func (p *pq) Push(x interface{}) { *p = append(*p, x.(entry)) }
func (p *pq) Pop() interface{} {
	old := *p
	x := old[len(old)-1]
	*p = old[:len(old)-1]
	return x
}

func nextLevel(rooms map[byte]room, prev map[byte]summary) map[byte]summary {
	out := map[byte]summary{}
	for name, rm := range rooms {
		tpl := rm.template
		n := len(tpl)
		mid := n / 2
		for side := 0; side < 4; side++ { // only the middle doorway of each side may lead inside
			for i := 0; i < n; i++ {
				if r, c := sideCell(n, side, i); i != mid && live(prev[tpl[r][c]], side) {
					panic("a non-middle doorway is open; this method does not apply")
				}
			}
		}
		var port [4]node
		for s := 0; s < 4; s++ {
			r, c := sideCell(n, s, mid)
			port[s] = node{r, c, s}
		}
		var res summary
		for a := 0; a < 4; a++ {
			dist := map[node]int64{port[a]: 0}
			q := &pq{{0, port[a]}}
			for q.Len() > 0 {
				e := heap.Pop(q).(entry)
				if e.d > dist[e.v] {
					continue
				}
				r, c, s := e.v.r, e.v.c, e.v.s
				relax := func(v node, w int64) {
					if old, ok := dist[v]; !ok || e.d+w < old {
						dist[v] = e.d + w
						heap.Push(q, entry{e.d + w, v})
					}
				}
				m := prev[tpl[r][c]][s]
				for b := 0; b < 4; b++ {
					if b != s && m[b] < inf {
						relax(node{r, c, b}, m[b])
					}
				}
				if nr, nc := r+step[s][0], c+step[s][1]; nr >= 0 && nr < n && nc >= 0 && nc < n {
					relax(node{nr, nc, step[s][2]}, 1)
				}
			}
			for b := 0; b < 4; b++ {
				if d, ok := dist[port[b]]; ok {
					res[a][b] = d
				} else {
					res[a][b] = inf
				}
			}
		}
		out[name] = res
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	rooms := parse(path)
	sum := map[byte]summary{}
	for name, rm := range rooms {
		sum[name] = mundaneSummary(rm.mundane)
	}
	for i := 0; i < levels; i++ {
		sum = nextLevel(rooms, sum)
	}
	fmt.Println(sum['T'][1][3]) // L -> R
	fmt.Println("*")
}
