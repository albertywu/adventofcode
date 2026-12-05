// Brute-force simulation over all plausible initial velocities (bounded by the target box).
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	m := regexp.MustCompile(`-?\d+`).FindAllString(string(data), -1)
	var n [4]int
	for i := range n {
		n[i], _ = strconv.Atoi(m[i])
	}
	x0, x1, y0, y1 := n[0], n[1], n[2], n[3]
	best, count := -1<<60, 0
	for vx0 := 0; vx0 <= x1; vx0++ {
		for vy0 := y0; vy0 <= -y0; vy0++ {
			x, y, top, vx, vy := 0, 0, 0, vx0, vy0
			for x <= x1 && y >= y0 {
				x += vx
				y += vy
				if y > top {
					top = y
				}
				if vx > 0 {
					vx--
				}
				vy--
				if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
					count++
					if top > best {
						best = top
					}
					break
				}
			}
		}
	}
	fmt.Println(best)
	fmt.Println(count)
}
