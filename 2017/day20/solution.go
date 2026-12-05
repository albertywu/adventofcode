// Simulate enough ticks for the swarm to settle; part 1 = closest particle at the end, part 2 = survivors after collisions.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type P [9]int

func step(p *P) {
	p[3] += p[6]
	p[4] += p[7]
	p[5] += p[8]
	p[0] += p[3]
	p[1] += p[4]
	p[2] += p[5]
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func dist(p P) int { return abs(p[0]) + abs(p[1]) + abs(p[2]) }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	var ps []P
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		var p P
		for i, m := range re.FindAllString(l, -1) {
			p[i], _ = strconv.Atoi(m)
		}
		ps = append(ps, p)
	}
	const ticks = 1000
	a := append([]P(nil), ps...)
	for t := 0; t < ticks; t++ {
		for i := range a {
			step(&a[i])
		}
	}
	best := 0
	for i := range a {
		if dist(a[i]) < dist(a[best]) {
			best = i
		}
	}
	fmt.Println(best)
	b := append([]P(nil), ps...)
	for t := 0; t < ticks; t++ {
		seen := map[[3]int]int{}
		for _, p := range b {
			seen[[3]int{p[0], p[1], p[2]}]++
		}
		var nb []P
		for _, p := range b {
			if seen[[3]int{p[0], p[1], p[2]}] == 1 {
				nb = append(nb, p)
			}
		}
		b = nb
		for i := range b {
			step(&b[i])
		}
	}
	fmt.Println(len(b))
}
