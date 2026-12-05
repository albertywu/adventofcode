// Day 8: for each ordered pair of same-frequency antennas, extend the line beyond the first (one step for part 1, all steps for part 2).
package main

import (
	"fmt"
	"os"
	"strings"
)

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
	ant := map[byte][][2]int{}
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			if g[r][c] != '.' {
				ant[g[r][c]] = append(ant[g[r][c]], [2]int{r, c})
			}
		}
	}
	a1, a2 := map[int]bool{}, map[int]bool{}
	for _, pts := range ant {
		for _, p := range pts {
			for _, q := range pts {
				if p == q {
					continue
				}
				dr, dc := p[0]-q[0], p[1]-q[1]
				r, c := p[0], p[1]
				for k := 0; r >= 0 && r < H && c >= 0 && c < W; k++ {
					a2[r*W+c] = true
					if k == 1 {
						a1[r*W+c] = true
					}
					r += dr
					c += dc
				}
			}
		}
	}
	fmt.Println(len(a1))
	fmt.Println(len(a2))
}
