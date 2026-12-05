// Depth-first search over spell choices with pruning by best mana spent so far; part 2 loses 1 hp per player turn.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

type state struct{ hp, mana, bh, sh, po, rc, armor int }

var cost = [5]int{53, 73, 113, 173, 229}
var bdmg, bhp, best int

func effects(s *state) {
	s.armor = 0
	if s.sh > 0 {
		s.armor = 7
		s.sh--
	}
	if s.po > 0 {
		s.bh -= 3
		s.po--
	}
	if s.rc > 0 {
		s.mana += 101
		s.rc--
	}
}

func dfs(s state, spent int, hard bool) {
	if spent >= best {
		return
	}
	if hard {
		s.hp--
		if s.hp <= 0 {
			return
		}
	}
	effects(&s)
	if s.bh <= 0 {
		best = spent
		return
	}
	for i := 0; i < 5; i++ {
		if cost[i] > s.mana || (i == 2 && s.sh > 0) || (i == 3 && s.po > 0) || (i == 4 && s.rc > 0) {
			continue
		}
		t := s
		t.mana -= cost[i]
		switch i {
		case 0:
			t.bh -= 4
		case 1:
			t.bh -= 2
			t.hp += 2
		case 2:
			t.sh = 6
		case 3:
			t.po = 6
		case 4:
			t.rc = 5
		}
		sp := spent + cost[i]
		if t.bh > 0 {
			effects(&t)
			if t.bh > 0 {
				d := bdmg - t.armor
				if d < 1 {
					d = 1
				}
				t.hp -= d
				if t.hp <= 0 {
					continue
				}
			}
		}
		if t.bh <= 0 {
			if sp < best {
				best = sp
			}
			continue
		}
		dfs(t, sp, hard)
	}
}

func solve(hard bool) int {
	best = 1 << 60
	dfs(state{hp: 50, mana: 500, bh: bhp}, 0, hard)
	return best
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	b, _ := os.ReadFile(p)
	m := regexp.MustCompile(`\d+`).FindAllString(string(b), -1)
	bhp, _ = strconv.Atoi(m[0])
	bdmg, _ = strconv.Atoi(m[1])
	fmt.Println(solve(false))
	fmt.Println(solve(true))
}
