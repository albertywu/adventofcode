// Part 1: count distinct reduced directions from each asteroid. Part 2: from the best one, sweep
// clockwise from "up", vaporizing the nearest asteroid per direction each rotation; take the 200th.
package main

import (
	"fmt"
	"math"
	"os"
	"sort"
	"strings"
)

type pt struct{ x, y int }

func gcd(a, b int) int {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func direction(a, b pt) pt {
	dx, dy := b.x-a.x, b.y-a.y
	g := gcd(abs(dx), abs(dy))
	return pt{dx / g, dy / g}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var rocks []pt
	for y, row := range strings.Fields(string(data)) {
		for x, c := range row {
			if c == '#' {
				rocks = append(rocks, pt{x, y})
			}
		}
	}
	best, bestCount := rocks[0], 0
	for _, a := range rocks {
		seen := map[pt]bool{}
		for _, b := range rocks {
			if b != a {
				seen[direction(a, b)] = true
			}
		}
		if len(seen) > bestCount {
			best, bestCount = a, len(seen)
		}
	}
	fmt.Println(bestCount)

	byDir := map[pt][]pt{}
	for _, b := range rocks {
		if b != best {
			d := direction(best, b)
			byDir[d] = append(byDir[d], b)
		}
	}
	dist := func(b pt) int { return abs(b.x-best.x) + abs(b.y-best.y) }
	var order []pt
	for d, list := range byDir {
		sort.Slice(list, func(i, j int) bool { return dist(list[i]) < dist(list[j]) }) // nearest first
		order = append(order, d)
	}
	angle := func(d pt) float64 {
		return math.Mod(math.Atan2(float64(d.x), -float64(d.y))+2*math.Pi, 2*math.Pi)
	}
	sort.Slice(order, func(i, j int) bool { return angle(order[i]) < angle(order[j]) })
	count := 0
	for {
		for _, d := range order {
			if list := byDir[d]; len(list) > 0 {
				byDir[d] = list[1:]
				count++
				if count == 200 {
					fmt.Println(list[0].x*100 + list[0].y)
					return
				}
			}
		}
	}
}
