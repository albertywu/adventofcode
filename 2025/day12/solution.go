// Per region: reject if present cells exceed the area, accept if every present fits in its own
// 3x3 block, otherwise exact backtracking (fill the first free cell with a piece, or leave it empty).
package main

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

type cell struct{ r, c int }

var shapes [][]cell
var orients [][][]cell

func orientations(cells []cell) [][]cell {
	seen := map[string][]cell{}
	cur := cells
	for f := 0; f < 2; f++ {
		for k := 0; k < 4; k++ {
			nx := make([]cell, len(cur))
			for i, p := range cur {
				nx[i] = cell{p.c, -p.r}
			}
			cur = nx
			mr, mc := cur[0].r, cur[0].c
			for _, p := range cur {
				if p.r < mr {
					mr = p.r
				}
				if p.c < mc {
					mc = p.c
				}
			}
			norm := make([]cell, len(cur))
			for i, p := range cur {
				norm[i] = cell{p.r - mr, p.c - mc}
			}
			sort.Slice(norm, func(a, b int) bool {
				if norm[a].r != norm[b].r {
					return norm[a].r < norm[b].r
				}
				return norm[a].c < norm[b].c
			})
			seen[fmt.Sprint(norm)] = norm
		}
		nx := make([]cell, len(cur))
		for i, p := range cur {
			nx[i] = cell{p.r, -p.c}
		}
		cur = nx
	}
	var out [][]cell
	for _, o := range seen {
		rel := make([]cell, len(o))
		for i, p := range o {
			rel[i] = cell{p.r - o[0].r, p.c - o[0].c}
		}
		out = append(out, rel)
	}
	return out
}

func fits(w, h int, counts []int) bool {
	grid := make([]bool, w*h)
	slack0 := w * h
	for i, n := range counts {
		slack0 -= n * len(shapes[i])
	}
	var rec func(pos, slack int) bool
	rec = func(pos, slack int) bool {
		for pos < w*h && grid[pos] {
			pos++
		}
		done := true
		for _, n := range counts {
			if n != 0 {
				done = false
			}
		}
		if done {
			return true
		}
		if pos >= w*h {
			return false
		}
		r, c := pos/w, pos%w
		for k := range counts {
			if counts[k] == 0 {
				continue
			}
			for _, o := range orients[k] {
				cells := make([]int, 0, len(o))
				ok := true
				for _, d := range o {
					rr, cc := r+d.r, c+d.c
					if rr < 0 || rr >= h || cc < 0 || cc >= w || grid[rr*w+cc] {
						ok = false
						break
					}
					cells = append(cells, rr*w+cc)
				}
				if !ok {
					continue
				}
				for _, x := range cells {
					grid[x] = true
				}
				counts[k]--
				res := rec(pos+1, slack)
				counts[k]++
				for _, x := range cells {
					grid[x] = false
				}
				if res {
					return true
				}
			}
		}
		if slack > 0 {
			grid[pos] = true
			res := rec(pos+1, slack-1)
			grid[pos] = false
			return res
		}
		return false
	}
	return rec(0, slack0)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	text := string(data)
	reHead := regexp.MustCompile(`^\d+:$`)
	for _, b := range strings.Split(strings.TrimSpace(text), "\n\n") {
		lines := strings.Split(b, "\n")
		if reHead.MatchString(strings.TrimSpace(lines[0])) {
			var cells []cell
			for r, row := range lines[1:] {
				for c, ch := range row {
					if ch == '#' {
						cells = append(cells, cell{r, c})
					}
				}
			}
			shapes = append(shapes, cells)
		}
	}
	for _, s := range shapes {
		orients = append(orients, orientations(s))
	}
	re := regexp.MustCompile(`^(\d+)x(\d+):\s*(.*)$`)
	p1 := 0
	for _, l := range strings.Split(text, "\n") {
		m := re.FindStringSubmatch(strings.TrimRight(l, "\r"))
		if m == nil {
			continue
		}
		w, _ := strconv.Atoi(m[1])
		h, _ := strconv.Atoi(m[2])
		var counts []int
		for _, f := range strings.Fields(m[3]) {
			n, _ := strconv.Atoi(f)
			counts = append(counts, n)
		}
		area, total := 0, 0
		for i, n := range counts {
			area += n * len(shapes[i])
			total += n
		}
		if area > w*h {
			continue
		}
		if (w/3)*(h/3) >= total || fits(w, h, counts) {
			p1++
		}
	}
	fmt.Println(p1)
	fmt.Println("*")
}
