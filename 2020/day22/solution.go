// Crab Combat with slices; part 2 is Recursive Combat with per-game seen-state set (repeat => player 1 wins).
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func parse(s string) []int {
	var out []int
	for _, l := range strings.Split(s, "\n")[1:] {
		v, _ := strconv.Atoi(l)
		out = append(out, v)
	}
	return out
}

func score(d []int) int {
	s := 0
	for i, c := range d {
		s += c * (len(d) - i)
	}
	return s
}

func play(p1, p2 []int, recursive bool) (int, []int) {
	p1 = append([]int(nil), p1...)
	p2 = append([]int(nil), p2...)
	seen := map[string]bool{}
	for len(p1) > 0 && len(p2) > 0 {
		if recursive {
			key := fmt.Sprint(p1, p2)
			if seen[key] {
				return 1, p1
			}
			seen[key] = true
		}
		x, y := p1[0], p2[0]
		p1, p2 = p1[1:], p2[1:]
		var p1wins bool
		if recursive && len(p1) >= x && len(p2) >= y {
			w, _ := play(p1[:x], p2[:y], true)
			p1wins = w == 1
		} else {
			p1wins = x > y
		}
		if p1wins {
			p1 = append(p1, x, y)
		} else {
			p2 = append(p2, y, x)
		}
	}
	if len(p1) > 0 {
		return 1, p1
	}
	return 2, p2
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	d1, d2 := parse(parts[0]), parse(parts[1])
	_, w := play(d1, d2, false)
	fmt.Println(score(w))
	_, w = play(d1, d2, true)
	fmt.Println(score(w))
}
