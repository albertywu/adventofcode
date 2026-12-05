// Day 4: count XMAS in 8 directions; part 2 counts X-shaped MAS (both diagonals are MAS/SAM around an A).
package main

import (
	"fmt"
	"os"
	"strings"
)

func ms(a, b byte) bool { return (a == 'M' && b == 'S') || (a == 'S' && b == 'M') }

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	var g []string
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) != "" {
			g = append(g, strings.TrimSpace(l))
		}
	}
	H, W := len(g), len(g[0])
	p1, p2 := 0, 0
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			for dr := -1; dr <= 1; dr++ {
				for dc := -1; dc <= 1; dc++ {
					if dr == 0 && dc == 0 {
						continue
					}
					ok := true
					for k := 0; k < 4 && ok; k++ {
						y, x := r+dr*k, c+dc*k
						ok = y >= 0 && y < H && x >= 0 && x < W && g[y][x] == "XMAS"[k]
					}
					if ok {
						p1++
					}
				}
			}
			if g[r][c] == 'A' && r > 0 && r < H-1 && c > 0 && c < W-1 &&
				ms(g[r-1][c-1], g[r+1][c+1]) && ms(g[r-1][c+1], g[r+1][c-1]) {
				p2++
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
