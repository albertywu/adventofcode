// Day 3: count trees hit on a horizontally repeating grid for each slope (right, down).
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g := strings.Fields(string(data))
	trees := func(dx, dy int) int {
		n := 0
		for y := 0; y < len(g); y += dy {
			if g[y][(y/dy*dx)%len(g[0])] == '#' {
				n++
			}
		}
		return n
	}
	fmt.Println(trees(3, 1))
	p := 1
	for _, s := range [][2]int{{1, 1}, {3, 1}, {5, 1}, {7, 1}, {1, 2}} {
		p *= trees(s[0], s[1])
	}
	fmt.Println(p)
}
