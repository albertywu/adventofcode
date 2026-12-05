// Direct simulation of the combat. Movement uses a BFS from the unit to find the nearest
// in-range square (ties by reading order), then BFS from that target to pick the first step.
// Part 2: raise elf attack power until the elves win without losing anyone.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

type unit struct {
	p  int
	t  byte
	hp int
}

var (
	W, H  int
	dirs  []int
	wall  []bool
	cells string
)

func bfs(occ []bool, src int) []int {
	dist := make([]int, W*H)
	for i := range dist {
		dist[i] = -1
	}
	dist[src] = 0
	q := []int{src}
	for i := 0; i < len(q); i++ {
		p := q[i]
		for _, d := range dirs {
			n := p + d
			if dist[n] < 0 && !wall[n] && !occ[n] {
				dist[n] = dist[p] + 1
				q = append(q, n)
			}
		}
	}
	return dist
}

// fight returns the outcome and false if abort was requested and an elf died.
func fight(elfPower int, abort bool) (int, bool) {
	var units []*unit
	for i := 0; i < len(cells); i++ {
		if cells[i] == 'G' || cells[i] == 'E' {
			units = append(units, &unit{i, cells[i], 200})
		}
	}
	rounds := 0
	for {
		sort.Slice(units, func(a, b int) bool { return units[a].p < units[b].p })
		for _, u := range units {
			if u.hp <= 0 {
				continue
			}
			var enemies []*unit
			for _, e := range units {
				if e.hp > 0 && e.t != u.t {
					enemies = append(enemies, e)
				}
			}
			if len(enemies) == 0 {
				sum := 0
				for _, x := range units {
					if x.hp > 0 {
						sum += x.hp
					}
				}
				return rounds * sum, true
			}
			occ := make([]bool, W*H)
			for _, x := range units {
				if x.hp > 0 {
					occ[x.p] = true
				}
			}
			inRange := make([]bool, W*H)
			for _, e := range enemies {
				for _, d := range dirs {
					inRange[e.p+d] = true
				}
			}
			if !inRange[u.p] {
				dist := bfs(occ, u.p)
				goal := -1
				for i := 0; i < W*H; i++ {
					if inRange[i] && dist[i] > 0 && (goal < 0 || dist[i] < dist[goal]) {
						goal = i
					}
				}
				if goal >= 0 {
					back := bfs(occ, goal)
					step := -1
					for _, d := range dirs {
						n := u.p + d
						if back[n] >= 0 && (step < 0 || back[n] < back[step]) {
							step = n
						}
					}
					u.p = step
				}
			}
			var target *unit
			for _, e := range enemies {
				diff := e.p - u.p
				if diff != -W && diff != -1 && diff != 1 && diff != W {
					continue
				}
				if target == nil || e.hp < target.hp || (e.hp == target.hp && e.p < target.p) {
					target = e
				}
			}
			if target != nil {
				if u.t == 'E' {
					target.hp -= elfPower
				} else {
					target.hp -= 3
				}
				if target.hp <= 0 && target.t == 'E' && abort {
					return 0, false
				}
			}
		}
		alive := units[:0]
		for _, u := range units {
			if u.hp > 0 {
				alive = append(alive, u)
			}
		}
		units = alive
		rounds++
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var lines []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			lines = append(lines, l)
		}
	}
	H, W = len(lines), len(lines[0])
	dirs = []int{-W, -1, 1, W}
	cells = strings.Join(lines, "")
	wall = make([]bool, len(cells))
	for i := range cells {
		wall[i] = cells[i] == '#'
	}
	out, _ := fight(3, false)
	fmt.Println(out)
	for power := 4; ; power++ {
		if out, ok := fight(power, true); ok {
			fmt.Println(out)
			return
		}
	}
}
