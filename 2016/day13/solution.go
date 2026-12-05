// BFS over the implicit maze; part 1 = steps to (31,39), part 2 = cells reachable within 50 steps.
package main

import (
	"fmt"
	"math/bits"
	"os"
	"strconv"
	"strings"
)

type pt struct{ x, y int }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	fav, _ := strconv.Atoi(strings.TrimSpace(string(b)))
	isOpen := func(x, y int) bool {
		return bits.OnesCount(uint(x*x+3*x+2*x*y+y+y*y+fav))%2 == 0
	}
	dist := map[pt]int{{1, 1}: 0}
	q := []pt{{1, 1}}
	for i := 0; i < len(q); i++ {
		p := q[i]
		d := dist[p]
		for _, n := range []pt{{p.x + 1, p.y}, {p.x - 1, p.y}, {p.x, p.y + 1}, {p.x, p.y - 1}} {
			if _, seen := dist[n]; n.x >= 0 && n.y >= 0 && !seen && isOpen(n.x, n.y) {
				dist[n] = d + 1
				if d+1 < 200 {
					q = append(q, n)
				}
			}
		}
	}
	cnt := 0
	for _, d := range dist {
		if d <= 50 {
			cnt++
		}
	}
	fmt.Println(dist[pt{31, 39}])
	fmt.Println(cnt)
}
