// Cellular automaton. Part 1: 10 steps. Part 2: 1e9 steps via cycle detection on grid states.
package main

import (
	"fmt"
	"os"
	"strings"
)

func step(g []string) []string {
	h, w := len(g), len(g[0])
	out := make([]string, h)
	for r := 0; r < h; r++ {
		row := make([]byte, w)
		for c := 0; c < w; c++ {
			t, y := 0, 0
			for dr := -1; dr <= 1; dr++ {
				for dc := -1; dc <= 1; dc++ {
					rr, cc := r+dr, c+dc
					if (dr == 0 && dc == 0) || rr < 0 || rr >= h || cc < 0 || cc >= w {
						continue
					}
					switch g[rr][cc] {
					case '|':
						t++
					case '#':
						y++
					}
				}
			}
			ch := g[r][c]
			switch ch {
			case '.':
				if t >= 3 {
					ch = '|'
				}
			case '|':
				if y >= 3 {
					ch = '#'
				}
			default:
				if y >= 1 && t >= 1 {
					ch = '#'
				} else {
					ch = '.'
				}
			}
			row[c] = ch
		}
		out[r] = string(row)
	}
	return out
}

func value(g []string) int {
	s := strings.Join(g, "")
	return strings.Count(s, "|") * strings.Count(s, "#")
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var g []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			g = append(g, l)
		}
	}
	seen := map[string]int{}
	var vals []int
	p1, p2, i, start := -1, 0, 0, 0
	for {
		if i == 10 {
			p1 = value(g)
		}
		key := strings.Join(g, "\n")
		if s, ok := seen[key]; ok {
			start = s
			p2 = vals[start+(1000000000-start)%(i-start)]
			break
		}
		seen[key] = i
		vals = append(vals, value(g))
		g = step(g)
		i++
	}
	if p1 < 0 {
		if 10 < len(vals) {
			p1 = vals[10]
		} else {
			p1 = vals[start+(10-start)%(i-start)]
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
