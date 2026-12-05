// Langton-style walk over a sparse map of node states; part 1 has 2 states (10k bursts), part 2 has 4 (10M bursts).
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ x, y int }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var rows []string
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) != "" {
			rows = append(rows, strings.TrimSpace(l))
		}
	}
	// states: 0 clean, 1 weakened, 2 infected, 3 flagged
	start := map[pt]int8{}
	for y, row := range rows {
		for x, ch := range row {
			if ch == '#' {
				start[pt{x, y}] = 2
			}
		}
	}
	cx, cy := len(rows[0])/2, len(rows)/2
	run := func(bursts int, part2 bool) int {
		grid := make(map[pt]int8, len(start))
		for k, v := range start {
			grid[k] = v
		}
		x, y, dx, dy := cx, cy, 0, -1
		infected := 0
		for i := 0; i < bursts; i++ {
			p := pt{x, y}
			s := grid[p]
			switch s {
			case 0:
				dx, dy = dy, -dx
			case 2:
				dx, dy = -dy, dx
			case 3:
				dx, dy = -dx, -dy
			}
			if part2 {
				s = (s + 1) % 4
			} else if s == 0 {
				s = 2
			} else {
				s = 0
			}
			if s == 2 {
				infected++
			}
			grid[p] = s
			x += dx
			y += dy
		}
		return infected
	}
	fmt.Println(run(10000, false))
	fmt.Println(run(10000000, true))
}
