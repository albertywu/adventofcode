// Day 10: trace the loop from S; part 1 = loop length / 2; part 2 = shoelace area then Pick's theorem for interior tiles.
package main

import (
	"fmt"
	"os"
	"strings"
)

var dirs = map[byte][2]int{'N': {-1, 0}, 'S': {1, 0}, 'E': {0, 1}, 'W': {0, -1}}
var opp = map[byte]byte{'N': 'S', 'S': 'N', 'E': 'W', 'W': 'E'}
var pipe = map[byte]string{'|': "NS", '-': "EW", 'L': "NE", 'J': "NW", '7': "SW", 'F': "SE"}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g := strings.Fields(string(data))
	sr, sc := 0, 0
	for r, row := range g {
		if i := strings.IndexByte(row, 'S'); i >= 0 {
			sr, sc = r, i
		}
	}
	var r, c int
	var d byte
	for _, dd := range []byte("NESW") {
		d = dd
		r, c = sr+dirs[d][0], sc+dirs[d][1]
		if r >= 0 && r < len(g) && c >= 0 && c < len(g[0]) && strings.IndexByte(pipe[g[r][c]], opp[d]) >= 0 {
			break
		}
	}
	pts := [][2]int{{sr, sc}}
	for r != sr || c != sc {
		pts = append(pts, [2]int{r, c})
		for _, x := range []byte(pipe[g[r][c]]) {
			if x != opp[d] {
				d = x
				break
			}
		}
		r, c = r+dirs[d][0], c+dirs[d][1]
	}
	n := len(pts)
	area2 := 0
	for i := 0; i < n; i++ {
		p, q := pts[i], pts[(i+1)%n]
		area2 += p[0]*q[1] - q[0]*p[1]
	}
	if area2 < 0 {
		area2 = -area2
	}
	fmt.Println(n / 2)
	fmt.Println(area2/2 - n/2 + 1)
}
