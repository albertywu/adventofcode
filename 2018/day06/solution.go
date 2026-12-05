// Brute force the bounding box: nearest-point ownership (border owners are infinite) and total-distance region.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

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
	var pts [][2]int
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		f := strings.Split(l, ",")
		x, _ := strconv.Atoi(strings.TrimSpace(f[0]))
		y, _ := strconv.Atoi(strings.TrimSpace(f[1]))
		pts = append(pts, [2]int{x, y})
	}
	limit := 32 // the puzzle example uses 32
	if len(pts) > 10 {
		limit = 10000
	}
	x0, x1, y0, y1 := pts[0][0], pts[0][0], pts[0][1], pts[0][1]
	for _, p := range pts {
		x0, x1 = min(x0, p[0]), max(x1, p[0])
		y0, y1 = min(y0, p[1]), max(y1, p[1])
	}
	area := make([]int, len(pts))
	infinite := make([]bool, len(pts))
	region := 0
	margin := limit/len(pts) + 1
	for y := y0 - margin; y <= y1+margin; y++ {
		for x := x0 - margin; x <= x1+margin; x++ {
			sum, mn, cnt, owner := 0, 1<<60, 0, -1
			for i, p := range pts {
				d := abs(x-p[0]) + abs(y-p[1])
				sum += d
				if d < mn {
					mn, cnt, owner = d, 1, i
				} else if d == mn {
					cnt++
				}
			}
			if sum < limit {
				region++
			}
			if x >= x0 && x <= x1 && y >= y0 && y <= y1 && cnt == 1 {
				area[owner]++
				if x == x0 || x == x1 || y == y0 || y == y1 {
					infinite[owner] = true
				}
			}
		}
	}
	best := 0
	for i, a := range area {
		if !infinite[i] && a > best {
			best = a
		}
	}
	fmt.Println(best)
	fmt.Println(region)
}
