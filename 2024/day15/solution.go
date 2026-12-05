// Simulate pushes on the grid. Part 2 widens the map; a push collects every cell that must move (BFS).
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ y, x int }

var moves string

func run(rows []string, boxch byte) int {
	g := make([][]byte, len(rows))
	var r, c int
	for i, row := range rows {
		g[i] = []byte(row)
		if j := strings.IndexByte(row, '@'); j >= 0 {
			r, c = i, j
		}
	}
	dirs := map[byte][2]int{'^': {-1, 0}, 'v': {1, 0}, '<': {0, -1}, '>': {0, 1}}
	for k := 0; k < len(moves); k++ {
		d := dirs[moves[k]]
		dr, dc := d[0], d[1]
		todo := []pt{{r, c}}
		seen := map[pt]bool{{r, c}: true}
		ok := true
		for i := 0; i < len(todo) && ok; i++ {
			ny, nx := todo[i].y+dr, todo[i].x+dc
			var nxt []pt
			switch g[ny][nx] {
			case '#':
				ok = false
			case 'O':
				nxt = []pt{{ny, nx}}
			case '[':
				nxt = []pt{{ny, nx}}
				if dc == 0 {
					nxt = append(nxt, pt{ny, nx + 1})
				}
			case ']':
				nxt = []pt{{ny, nx}}
				if dc == 0 {
					nxt = append(nxt, pt{ny, nx - 1})
				}
			}
			for _, p := range nxt {
				if !seen[p] {
					seen[p] = true
					todo = append(todo, p)
				}
			}
		}
		if !ok {
			continue
		}
		vals := make([]byte, len(todo))
		for i, p := range todo {
			vals[i] = g[p.y][p.x]
		}
		for _, p := range todo {
			g[p.y][p.x] = '.'
		}
		for i, p := range todo {
			g[p.y+dr][p.x+dc] = vals[i]
		}
		r, c = r+dr, c+dc
	}
	sum := 0
	for y, row := range g {
		for x, ch := range row {
			if ch == boxch {
				sum += 100*y + x
			}
		}
	}
	return sum
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	moves = strings.ReplaceAll(parts[1], "\n", "")
	rows := strings.Split(parts[0], "\n")
	rep := map[rune]string{'#': "##", 'O': "[]", '.': "..", '@': "@."}
	wide := make([]string, len(rows))
	for i, row := range rows {
		var sb strings.Builder
		for _, ch := range row {
			sb.WriteString(rep[ch])
		}
		wide[i] = sb.String()
	}
	fmt.Println(run(rows, 'O'))
	fmt.Println(run(wide, '['))
}
