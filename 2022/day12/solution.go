// One BFS from E walking downhill in reverse (can step to neighbor if its height >= current-1): p1 = distance to S, p2 = nearest 'a'.
package main

import (
	"fmt"
	"os"
	"strings"
)

func height(ch byte) int {
	switch ch {
	case 'S':
		return 'a'
	case 'E':
		return 'z'
	}
	return int(ch)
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
	R, C := len(g), len(g[0])
	var s, e [2]int
	dist := make([][]int, R)
	for r := range g {
		dist[r] = make([]int, C)
		for c := range dist[r] {
			dist[r][c] = -1
			if g[r][c] == 'S' {
				s = [2]int{r, c}
			}
			if g[r][c] == 'E' {
				e = [2]int{r, c}
			}
		}
	}
	dist[e[0]][e[1]] = 0
	q := [][2]int{e}
	p1, p2 := -1, -1
	for i := 0; i < len(q); i++ {
		r, c := q[i][0], q[i][1]
		h := height(g[r][c])
		if r == s[0] && c == s[1] {
			p1 = dist[r][c]
		}
		if p2 < 0 && h == 'a' {
			p2 = dist[r][c]
		}
		for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
			nr, nc := r+d[0], c+d[1]
			if nr >= 0 && nr < R && nc >= 0 && nc < C && dist[nr][nc] < 0 && height(g[nr][nc]) >= h-1 {
				dist[nr][nc] = dist[r][c] + 1
				q = append(q, [2]int{nr, nc})
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
