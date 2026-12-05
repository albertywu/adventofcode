// Day 23: simulate elf proposal rounds on a set of coordinates; part 1 = empty tiles in the bounding box after
// 10 rounds, part 2 = first round in which nobody moves.
package main

import (
	"fmt"
	"os"
	"strings"
)

type P struct{ r, c int }

var rules = []struct {
	cells [3]P
	step  P
}{
	{[3]P{{-1, -1}, {-1, 0}, {-1, 1}}, P{-1, 0}},
	{[3]P{{1, -1}, {1, 0}, {1, 1}}, P{1, 0}},
	{[3]P{{-1, -1}, {0, -1}, {1, -1}}, P{0, -1}},
	{[3]P{{-1, 1}, {0, 1}, {1, 1}}, P{0, 1}},
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var elves []P
	for r, line := range strings.Split(string(data), "\n") {
		for c, ch := range line {
			if ch == '#' {
				elves = append(elves, P{r, c})
			}
		}
	}
	k := 0
	for moved := true; moved; {
		occ := make(map[P]bool, len(elves))
		for _, e := range elves {
			occ[e] = true
		}
		props := make([]*P, len(elves))
		count := map[P]int{}
		for idx, e := range elves {
			alone := true
			for dr := -1; dr <= 1; dr++ {
				for dc := -1; dc <= 1; dc++ {
					if (dr != 0 || dc != 0) && occ[P{e.r + dr, e.c + dc}] {
						alone = false
					}
				}
			}
			if alone {
				continue
			}
			for i := 0; i < 4; i++ {
				rule := rules[(k+i)%4]
				free := true
				for _, d := range rule.cells {
					if occ[P{e.r + d.r, e.c + d.c}] {
						free = false
					}
				}
				if free {
					np := P{e.r + rule.step.r, e.c + rule.step.c}
					props[idx] = &np
					count[np]++
					break
				}
			}
		}
		moved = false
		for idx, p := range props {
			if p != nil && count[*p] == 1 {
				elves[idx] = *p
				moved = true
			}
		}
		k++
		if k == 10 {
			minR, maxR, minC, maxC := 1<<30, -(1 << 30), 1<<30, -(1 << 30)
			for _, e := range elves {
				minR, maxR = min(minR, e.r), max(maxR, e.r)
				minC, maxC = min(minC, e.c), max(maxC, e.c)
			}
			fmt.Println((maxR-minR+1)*(maxC-minC+1) - len(elves))
		}
	}
	fmt.Println(k)
}
