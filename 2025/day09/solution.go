// Part 1: max rectangle over all red pairs. Part 2: compress coordinates (breakpoints at v and v+1, so every
// cell is uniformly green or not), classify each cell by its corner tile (on the loop, or inside by ray casting),
// prefix-sum the non-green cells; a rectangle is valid iff it covers zero of them.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func uniq(v []int64) ([]int64, map[int64]int) {
	sort.Slice(v, func(a, b int) bool { return v[a] < v[b] })
	out := []int64{}
	for i, x := range v {
		if i == 0 || x != v[i-1] {
			out = append(out, x)
		}
	}
	idx := map[int64]int{}
	for i, x := range out {
		idx[x] = i
	}
	return out, idx
}

func minmax(a, b int64) (int64, int64) {
	if a < b {
		return a, b
	}
	return b, a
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
	var px, py []int64
	for _, l := range strings.Split(string(data), "\n") {
		l = strings.TrimSpace(l)
		if l == "" {
			continue
		}
		f := strings.Split(l, ",")
		x, _ := strconv.ParseInt(f[0], 10, 64)
		y, _ := strconv.ParseInt(f[1], 10, 64)
		px = append(px, x)
		py = append(py, y)
	}
	n := len(px)
	var rx, ry []int64
	for i := 0; i < n; i++ {
		rx = append(rx, px[i], px[i]+1)
		ry = append(ry, py[i], py[i]+1)
	}
	xs, xi := uniq(rx)
	ys, yi := uniq(ry)
	W, H := len(xs)-1, len(ys)-1

	green := make([][]bool, H)
	for i := range green {
		green[i] = make([]bool, W)
	}
	type edge struct{ x, y0, y1 int64 }
	var vert []edge
	for k := 0; k < n; k++ {
		j := (k + 1) % n
		x0, x1 := minmax(px[k], px[j])
		y0, y1 := minmax(py[k], py[j])
		if px[k] == px[j] {
			vert = append(vert, edge{px[k], y0, y1})
		}
		for cy := yi[y0]; cy < yi[y1+1]; cy++ {
			for cx := xi[x0]; cx < xi[x1+1]; cx++ {
				green[cy][cx] = true
			}
		}
	}
	for cy := 0; cy < H; cy++ {
		y := ys[cy]
		var cross []int64
		for _, e := range vert {
			if e.y0 <= y && y < e.y1 {
				cross = append(cross, e.x)
			}
		}
		sort.Slice(cross, func(a, b int) bool { return cross[a] < cross[b] })
		k, inside := 0, false
		for cx := 0; cx < W; cx++ {
			for k < len(cross) && cross[k] < xs[cx] {
				inside = !inside
				k++
			}
			if inside {
				green[cy][cx] = true
			}
		}
	}

	pre := make([][]int32, H+1)
	for i := range pre {
		pre[i] = make([]int32, W+1)
	}
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			v := int32(1)
			if green[y][x] {
				v = 0
			}
			pre[y+1][x+1] = pre[y][x+1] + pre[y+1][x] - pre[y][x] + v
		}
	}
	bad := func(x0, x1, y0, y1 int64) int32 {
		a, b, c, d := xi[x0], xi[x1+1], yi[y0], yi[y1+1]
		return pre[d][b] - pre[c][b] - pre[d][a] + pre[c][a]
	}

	var p1, p2 int64
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			x0, x1 := minmax(px[i], px[j])
			y0, y1 := minmax(py[i], py[j])
			a := (x1 - x0 + 1) * (y1 - y0 + 1)
			if a > p1 {
				p1 = a
			}
			if a > p2 && bad(x0, x1, y0, y1) == 0 {
				p2 = a
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
