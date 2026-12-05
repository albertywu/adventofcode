// Record first-visit step counts of wire 1 in a map, walk wire 2 and look up crossings.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type pt struct{ x, y int }

func walk(path string, visit func(p pt, s int)) {
	dirs := map[byte]pt{'R': {1, 0}, 'L': {-1, 0}, 'U': {0, 1}, 'D': {0, -1}}
	p, s := pt{}, 0
	for _, tok := range strings.Split(path, ",") {
		d := dirs[tok[0]]
		n, _ := strconv.Atoi(tok[1:])
		for i := 0; i < n; i++ {
			p = pt{p.x + d.x, p.y + d.y}
			s++
			visit(p, s)
		}
	}
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Fields(string(data))
	first := map[pt]int{}
	walk(lines[0], func(p pt, s int) {
		if _, ok := first[p]; !ok {
			first[p] = s
		}
	})
	best1, best2 := 1<<60, 1<<60
	walk(lines[1], func(p pt, s int) {
		if f, ok := first[p]; ok {
			best1 = min(best1, abs(p.x)+abs(p.y))
			best2 = min(best2, f+s)
		}
	})
	fmt.Println(best1)
	fmt.Println(best2)
}
