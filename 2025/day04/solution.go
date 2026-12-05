// Count '@' cells with <4 neighbouring '@' (p1); p2 repeatedly removes them until stable.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ y, x int }

var g [][]byte

func removable() []pt {
	var out []pt
	H, W := len(g), len(g[0])
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			if g[y][x] != '@' {
				continue
			}
			n := 0
			for dy := -1; dy <= 1; dy++ {
				for dx := -1; dx <= 1; dx++ {
					yy, xx := y+dy, x+dx
					if (dy != 0 || dx != 0) && yy >= 0 && yy < H && xx >= 0 && xx < W && g[yy][xx] == '@' {
						n++
					}
				}
			}
			if n < 4 {
				out = append(out, pt{y, x})
			}
		}
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Fields(string(data)) {
		g = append(g, []byte(l))
	}
	batch := removable()
	fmt.Println(len(batch))
	total := 0
	for len(batch) > 0 {
		total += len(batch)
		for _, p := range batch {
			g[p.y][p.x] = '.'
		}
		batch = removable()
	}
	fmt.Println(total)
}
