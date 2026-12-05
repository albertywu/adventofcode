// Day 14: simulate falling sand on a grid; part 1 stops when sand falls past the lowest rock, part 2 adds a floor.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

const W, H = 1200, 400

var rocks [W][H]bool
var maxy int

func simulate(floor bool) int {
	blocked := rocks
	count := 0
	path := [][2]int{{500, 0}}
	for len(path) > 0 {
		p := path[len(path)-1]
		x, y := p[0], p[1]
		if !floor && y > maxy {
			break
		}
		moved := false
		for _, nx := range []int{x, x - 1, x + 1} {
			ny := y + 1
			if !blocked[nx][ny] && !(floor && ny == maxy+2) {
				path = append(path, [2]int{nx, ny})
				moved = true
				break
			}
		}
		if !moved {
			blocked[x][y] = true
			count++
			path = path[:len(path)-1]
		}
	}
	return count
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var pts [][2]int
		for _, p := range strings.Split(line, "->") {
			xy := strings.Split(strings.TrimSpace(p), ",")
			x, _ := strconv.Atoi(xy[0])
			y, _ := strconv.Atoi(xy[1])
			pts = append(pts, [2]int{x, y})
		}
		for i := 0; i+1 < len(pts); i++ {
			a, b := pts[i], pts[i+1]
			for x := min(a[0], b[0]); x <= max(a[0], b[0]); x++ {
				for y := min(a[1], b[1]); y <= max(a[1], b[1]); y++ {
					rocks[x][y] = true
					maxy = max(maxy, y)
				}
			}
		}
	}
	fmt.Println(simulate(false))
	fmt.Println(simulate(true))
}
