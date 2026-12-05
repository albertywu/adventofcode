// Flood-fill regions; perimeter = plot edges facing a different plant, sides = number of region corners.
package main

import (
	"fmt"
	"os"
	"strings"
)

var g []string
var R, C int

func at(r, c int) byte {
	if r >= 0 && r < R && c >= 0 && c < C {
		return g[r][c]
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g = strings.Fields(string(data))
	R, C = len(g), len(g[0])
	seen := make([][]bool, R)
	for i := range seen {
		seen[i] = make([]bool, C)
	}
	orth := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	diag := [][2]int{{1, 1}, {1, -1}, {-1, 1}, {-1, -1}}
	p1, p2 := 0, 0
	for sr := 0; sr < R; sr++ {
		for sc := 0; sc < C; sc++ {
			if seen[sr][sc] {
				continue
			}
			ch := g[sr][sc]
			seen[sr][sc] = true
			stack := [][2]int{{sr, sc}}
			var cells [][2]int
			for len(stack) > 0 {
				p := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				cells = append(cells, p)
				for _, d := range orth {
					nr, nc := p[0]+d[0], p[1]+d[1]
					if at(nr, nc) == ch && !seen[nr][nc] {
						seen[nr][nc] = true
						stack = append(stack, [2]int{nr, nc})
					}
				}
			}
			perim, corners := 0, 0
			for _, p := range cells {
				r, c := p[0], p[1]
				for _, d := range orth {
					if at(r+d[0], c+d[1]) != ch {
						perim++
					}
				}
				// corners: for each diagonal direction, check the two orthogonal neighbours and the diagonal
				for _, d := range diag {
					a := at(r+d[0], c) == ch
					b := at(r, c+d[1]) == ch
					dd := at(r+d[0], c+d[1]) == ch
					if (!a && !b) || (a && b && !dd) {
						corners++
					}
				}
			}
			p1 += len(cells) * perim
			p2 += len(cells) * corners
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
