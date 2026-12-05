// Simulate a rope of N knots; each knot follows the one before it by sign-clamped steps. Count distinct tail cells (N=2, N=10).
package main

import (
	"fmt"
	"os"
	"strings"
)

func sign(x int) int {
	if x > 0 {
		return 1
	}
	if x < 0 {
		return -1
	}
	return 0
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

type pt struct{ x, y int }

func simulate(moves []string, n int) int {
	knots := make([]pt, n)
	seen := map[pt]bool{{0, 0}: true}
	dirs := map[byte]pt{'R': {1, 0}, 'L': {-1, 0}, 'U': {0, 1}, 'D': {0, -1}}
	for _, m := range moves {
		var d byte
		var k int
		fmt.Sscanf(m, "%c %d", &d, &k)
		for s := 0; s < k; s++ {
			knots[0].x += dirs[d].x
			knots[0].y += dirs[d].y
			for i := 1; i < n; i++ {
				dx, dy := knots[i-1].x-knots[i].x, knots[i-1].y-knots[i].y
				if abs(dx) > 1 || abs(dy) > 1 {
					knots[i].x += sign(dx)
					knots[i].y += sign(dy)
				}
			}
			seen[knots[n-1]] = true
		}
	}
	return len(seen)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var moves []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			moves = append(moves, l)
		}
	}
	fmt.Println(simulate(moves, 2))
	fmt.Println(simulate(moves, 10))
}
