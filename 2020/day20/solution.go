// Backtracking jigsaw over the 8 orientations of every tile; part 1 = corner id product, part 2 = sea monster scan.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type grid []string

func rot(g grid) grid {
	out := make(grid, len(g[0]))
	for c := range out {
		b := make([]byte, len(g))
		for r := range g {
			b[r] = g[len(g)-1-r][c]
		}
		out[c] = string(b)
	}
	return out
}

func flip(g grid) grid {
	out := make(grid, len(g))
	for i, row := range g {
		b := []byte(row)
		for l, r := 0, len(b)-1; l < r; l, r = l+1, r-1 {
			b[l], b[r] = b[r], b[l]
		}
		out[i] = string(b)
	}
	return out
}

func orients(g grid) []grid {
	var out []grid
	for i := 0; i < 4; i++ {
		out = append(out, g, flip(g))
		g = rot(g)
	}
	return out
}

func col(g grid, i int) string {
	b := make([]byte, len(g))
	for r := range g {
		b[r] = g[r][i]
	}
	return string(b)
}

var (
	ors    [][]grid
	placed [][2]int
	used   []bool
	n      int
	side   int
)

func get(pos int) grid { return ors[placed[pos][0]][placed[pos][1]] }

func solve(pos int) bool {
	if pos == n {
		return true
	}
	r, c := pos/side, pos%side
	for t := 0; t < n; t++ {
		if used[t] {
			continue
		}
		for o := 0; o < 8; o++ {
			g := ors[t][o]
			if c > 0 && col(get(pos-1), len(g[0])-1) != col(g, 0) {
				continue
			}
			if r > 0 && get(pos-side)[len(g)-1] != g[0] {
				continue
			}
			used[t] = true
			placed[pos] = [2]int{t, o}
			if solve(pos + 1) {
				return true
			}
			used[t] = false
		}
	}
	return false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var ids []int64
	for _, b := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		l := strings.Split(b, "\n")
		id, _ := strconv.ParseInt(l[0][5:len(l[0])-1], 10, 64)
		ids = append(ids, id)
		ors = append(ors, orients(grid(l[1:])))
	}
	n = len(ids)
	for side*side < n {
		side++
	}
	placed = make([][2]int, n)
	used = make([]bool, n)
	solve(0)
	var p int64 = 1
	for _, pos := range []int{0, side - 1, n - side, n - 1} {
		p *= ids[placed[pos][0]]
	}
	fmt.Println(p)
	var image grid
	for r := 0; r < side; r++ {
		for k := 1; k < 9; k++ {
			s := ""
			for c := 0; c < side; c++ {
				s += get(r*side + c)[k][1:9]
			}
			image = append(image, s)
		}
	}
	monster := []string{"                  # ", "#    ##    ##    ###", " #  #  #  #  #  #   "}
	var cells [][2]int
	for r, row := range monster {
		for c, ch := range row {
			if ch == '#' {
				cells = append(cells, [2]int{r, c})
			}
		}
	}
	total := strings.Count(strings.Join(image, ""), "#")
	for _, g := range orients(image) {
		hit := map[[2]int]bool{}
		for r := 0; r < len(g)-2; r++ {
			for c := 0; c < len(g[0])-19; c++ {
				ok := true
				for _, d := range cells {
					if g[r+d[0]][c+d[1]] != '#' {
						ok = false
						break
					}
				}
				if ok {
					for _, d := range cells {
						hit[[2]int{r + d[0], c + d[1]}] = true
					}
				}
			}
		}
		if len(hit) > 0 {
			fmt.Println(total - len(hit))
			break
		}
	}
}
