package main

import (
	"fmt"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
)

// Part 2 anchors (light ID -> x,y) and the light to locate; argv overrides them.
var anchors = [][3]int{{1, 47, 30}, {2, 29, 59}, {3, 56, 35}}
var target = 2026

// The 8 rotations/flips of the grid as (row, col) -> (x, y) linear maps.
var orients = [][4]int{{1, 0, 0, 1}, {0, 1, 1, 0}, {-1, 0, 0, 1}, {0, -1, 1, 0},
	{1, 0, 0, -1}, {0, 1, -1, 0}, {-1, 0, 0, -1}, {0, -1, -1, 0}}

func parse(path string) map[int]map[int]bool {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	adj := map[int]map[int]bool{}
	add := func(a, b int) {
		if adj[a] == nil {
			adj[a] = map[int]bool{}
		}
		adj[a][b] = true
	}
	for _, line := range strings.Fields(string(data)) {
		parts := strings.SplitN(line, "-", 2)
		a, _ := strconv.Atoi(parts[0])
		for _, s := range strings.Split(parts[1], ",") {
			b, _ := strconv.Atoi(s)
			add(a, b)
			add(b, a)
		}
	}
	return adj
}

func bfs(adj map[int]map[int]bool, s int) map[int]int {
	d := map[int]int{s: 0}
	q := []int{s}
	for i := 0; i < len(q); i++ {
		u := q[i]
		for v := range adj[u] {
			if _, ok := d[v]; !ok {
				d[v] = d[u] + 1
				q = append(q, v)
			}
		}
	}
	return d
}

// layout maps each light to (row, col) by distances from two corners on one side.
func layout(adj map[int]map[int]bool) (int, map[int][2]int) {
	n := int(math.Round(math.Sqrt(float64(len(adj)))))
	var corners []int
	for k, v := range adj {
		if len(v) == 2 {
			corners = append(corners, k)
		}
	}
	sort.Ints(corners)
	d0 := bfs(adj, corners[0])
	c1 := -1
	for _, c := range corners {
		if d0[c] == n-1 {
			c1 = c
			break
		}
	}
	d1 := bfs(adj, c1)
	pos := map[int][2]int{}
	for k := range adj {
		r := (d0[k] + d1[k] - (n - 1)) / 2
		pos[k] = [2]int{r, d0[k] - r}
	}
	return n, pos
}

func place(pos map[int][2]int) string {
	for _, o := range orients {
		f := func(p [2]int) (int, int) { return o[0]*p[0] + o[1]*p[1], o[2]*p[0] + o[3]*p[1] }
		fx, fy := f(pos[anchors[0][0]])
		tx, ty := anchors[0][1]-fx, anchors[0][2]-fy
		ok := true
		for _, an := range anchors {
			px, py := f(pos[an[0]])
			if px+tx != an[1] || py+ty != an[2] {
				ok = false
			}
		}
		if ok {
			x, y := f(pos[target])
			return fmt.Sprintf("%d,%d", x+tx, y+ty)
		}
	}
	panic("no orientation fits the anchors")
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	if len(os.Args) >= 6 {
		for i := 0; i < 3; i++ {
			xy := strings.Split(os.Args[2+i], ",")
			x, _ := strconv.Atoi(xy[0])
			y, _ := strconv.Atoi(xy[1])
			anchors[i] = [3]int{i + 1, x, y}
		}
		target, _ = strconv.Atoi(os.Args[5])
	}
	adj := parse(path)
	n, pos := layout(adj)
	h := (n - 1) / 2
	for k, p := range pos {
		if p == [2]int{h, h} {
			fmt.Println(k)
		}
	}
	fmt.Println(place(pos))
}
