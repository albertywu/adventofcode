// Day 20: BFS over the maze with portals as unit-cost edges. Part 2 adds a recursion level: inner portals go
// one level deeper, outer portals one level up (not allowed at level 0), and AA/ZZ only count at level 0.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ x, y int }
type state struct {
	p  pt
	lv int
}

var (
	grid  []string
	W, H  int
	dirs  = []pt{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	warp  = map[pt]pt{}
	cells = map[string][]pt{}
)

func at(x, y int) byte {
	if x >= 0 && x < W && y >= 0 && y < H {
		return grid[y][x]
	}
	return ' '
}

func isUpper(c byte) bool { return c >= 'A' && c <= 'Z' }
func outer(p pt) bool     { return p.x <= 2 || p.y <= 2 || p.x >= W-3 || p.y >= H-3 }

func bfs(start, end pt, recursive bool) int {
	maxLevel := len(cells) + 1
	seen := map[state]bool{{start, 0}: true}
	type item struct {
		s state
		d int
	}
	q := []item{{state{start, 0}, 0}}
	for h := 0; h < len(q); h++ {
		it := q[h]
		if it.s.p == end && it.s.lv == 0 {
			return it.d
		}
		var nxt []state
		for _, d := range dirs {
			n := pt{it.s.p.x + d.x, it.s.p.y + d.y}
			if at(n.x, n.y) == '.' {
				nxt = append(nxt, state{n, it.s.lv})
			}
		}
		if w, ok := warp[it.s.p]; ok {
			nl := it.s.lv
			if recursive {
				if outer(it.s.p) {
					nl--
				} else {
					nl++
				}
			}
			if nl >= 0 && nl <= maxLevel {
				nxt = append(nxt, state{w, nl})
			}
		}
		for _, s := range nxt {
			if !seen[s] {
				seen[s] = true
				q = append(q, item{s, it.d + 1})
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
	for len(lines) > 0 && strings.TrimSpace(lines[len(lines)-1]) == "" {
		lines = lines[:len(lines)-1]
	}
	H = len(lines)
	for _, l := range lines {
		if len(l) > W {
			W = len(l)
		}
	}
	for _, l := range lines {
		grid = append(grid, l+strings.Repeat(" ", W-len(l)))
	}
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			if grid[y][x] != '.' {
				continue
			}
			for _, d := range dirs {
				a, b := at(x+d.x, y+d.y), at(x+2*d.x, y+2*d.y)
				if isUpper(a) && isUpper(b) {
					lab := string([]byte{b, a})
					if d.x+d.y > 0 {
						lab = string([]byte{a, b})
					}
					cells[lab] = append(cells[lab], pt{x, y})
				}
			}
		}
	}
	for _, c := range cells {
		if len(c) == 2 {
			warp[c[0]] = c[1]
			warp[c[1]] = c[0]
		}
	}
	start, end := cells["AA"][0], cells["ZZ"][0]
	fmt.Println(bfs(start, end, false))
	fmt.Println(bfs(start, end, true))
}
