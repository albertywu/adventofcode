// Day 23: compress the maze into a graph of junctions (edge = corridor length), then DFS for the longest simple path. Part 1 obeys slopes, part 2 ignores them.
package main

import (
	"fmt"
	"os"
	"strings"
)

var grid []string
var H, W int

type pt struct{ r, c int }
type edge struct{ to, w int }

func neighbors(p pt, slopes bool) []pt {
	moves := [][2]int{{0, 1}, {0, -1}, {1, 0}, {-1, 0}}
	if slopes {
		switch grid[p.r][p.c] {
		case '>':
			moves = [][2]int{{0, 1}}
		case '<':
			moves = [][2]int{{0, -1}}
		case '^':
			moves = [][2]int{{-1, 0}}
		case 'v':
			moves = [][2]int{{1, 0}}
		}
	}
	var out []pt
	for _, m := range moves {
		nr, nc := p.r+m[0], p.c+m[1]
		if nr >= 0 && nr < H && nc >= 0 && nc < W && grid[nr][nc] != '#' {
			out = append(out, pt{nr, nc})
		}
	}
	return out
}

func longest(slopes bool, start, end pt) int {
	ids := map[pt]int{}
	var nodes []pt
	add := func(p pt) {
		if _, ok := ids[p]; !ok {
			ids[p] = len(nodes)
			nodes = append(nodes, p)
		}
	}
	add(start)
	add(end)
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			if grid[r][c] != '#' && len(neighbors(pt{r, c}, false)) > 2 {
				add(pt{r, c})
			}
		}
	}
	edges := make([][]edge, len(nodes))
	for id, node := range nodes {
		for _, first := range neighbors(node, slopes) {
			prev, cur, length := node, first, 1
			for {
				if _, ok := ids[cur]; ok {
					break
				}
				var nxt []pt
				for _, n := range neighbors(cur, slopes) {
					if n != prev {
						nxt = append(nxt, n)
					}
				}
				if len(nxt) == 0 {
					break
				}
				prev, cur, length = cur, nxt[0], length+1
			}
			if to, ok := ids[cur]; ok {
				edges[id] = append(edges[id], edge{to, length})
			}
		}
	}
	goal := ids[end]
	best := -1
	seen := make([]bool, len(nodes))
	var dfs func(u, dist int)
	dfs = func(u, dist int) {
		if u == goal {
			best = max(best, dist)
			return
		}
		for _, e := range edges[u] {
			if !seen[e.to] {
				seen[e.to] = true
				dfs(e.to, dist+e.w)
				seen[e.to] = false
			}
		}
	}
	seen[ids[start]] = true
	dfs(ids[start], 0)
	return best
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	grid = strings.Fields(string(data))
	H, W = len(grid), len(grid[0])
	start := pt{0, strings.IndexByte(grid[0], '.')}
	end := pt{H - 1, strings.IndexByte(grid[H-1], '.')}
	fmt.Println(longest(true, start, end))
	fmt.Println(longest(false, start, end))
}
