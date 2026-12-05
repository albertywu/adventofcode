// Simulate the fight (target selection by power/initiative, attacks by initiative).
// Part 2: scan boosts upward (outcome is non-monotonic); stalemates count as losses.
package main

import (
	"bufio"
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

type group struct {
	side, n, hp, dmg, ini int
	weak, imm             []string
	typ                   string
}

func has(l []string, s string) bool {
	for _, x := range l {
		if x == s {
			return true
		}
	}
	return false
}

func damage(a, d *group) int {
	if has(d.imm, a.typ) {
		return 0
	}
	p := a.n * a.dmg
	if has(d.weak, a.typ) {
		return p * 2
	}
	return p
}

func fight(groups []group, boost int) (int, int) {
	gs := make([]*group, len(groups))
	for i := range groups {
		g := groups[i]
		if g.side == 0 {
			g.dmg += boost
		}
		gs[i] = &g
	}
	for {
		alive := gs[:0:0]
		for _, g := range gs {
			if g.n > 0 {
				alive = append(alive, g)
			}
		}
		gs = alive
		sides := map[int]bool{}
		for _, g := range gs {
			sides[g.side] = true
		}
		if len(sides) < 2 {
			break
		}
		order := append([]*group(nil), gs...)
		sort.SliceStable(order, func(i, j int) bool {
			pi, pj := order[i].n*order[i].dmg, order[j].n*order[j].dmg
			if pi != pj {
				return pi > pj
			}
			return order[i].ini > order[j].ini
		})
		taken := map[*group]bool{}
		targets := map[*group]*group{}
		for _, a := range order {
			var best *group
			var bk [3]int
			for _, d := range gs {
				if d.side == a.side || taken[d] {
					continue
				}
				dm := damage(a, d)
				if dm == 0 {
					continue
				}
				k := [3]int{dm, d.n * d.dmg, d.ini}
				if best == nil || k[0] > bk[0] || (k[0] == bk[0] && (k[1] > bk[1] || (k[1] == bk[1] && k[2] > bk[2]))) {
					best, bk = d, k
				}
			}
			if best != nil {
				taken[best] = true
				targets[a] = best
			}
		}
		att := append([]*group(nil), gs...)
		sort.Slice(att, func(i, j int) bool { return att[i].ini > att[j].ini })
		killed := 0
		for _, a := range att {
			d, ok := targets[a]
			if a.n <= 0 || !ok {
				continue
			}
			k := damage(a, d) / d.hp
			if k > d.n {
				k = d.n
			}
			d.n -= k
			killed += k
		}
		if killed == 0 {
			return -1, 0
		}
	}
	total := 0
	for _, g := range gs {
		total += g.n
	}
	return gs[0].side, total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	f, _ := os.Open(path)
	defer f.Close()
	re := regexp.MustCompile(`(\d+) units each with (\d+) hit points (?:\((.*?)\) )?with an attack that does (\d+) (\w+) damage at initiative (\d+)`)
	var groups []group
	side := 0
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if strings.HasPrefix(line, "Immune") {
			side = 0
		} else if strings.HasPrefix(line, "Infection") {
			side = 1
		} else if line != "" {
			m := re.FindStringSubmatch(line)
			g := group{side: side, typ: m[5]}
			g.n, _ = strconv.Atoi(m[1])
			g.hp, _ = strconv.Atoi(m[2])
			g.dmg, _ = strconv.Atoi(m[4])
			g.ini, _ = strconv.Atoi(m[6])
			for _, part := range strings.Split(m[3], "; ") {
				if strings.HasPrefix(part, "weak to ") {
					g.weak = strings.Split(part[8:], ", ")
				} else if strings.HasPrefix(part, "immune to ") {
					g.imm = strings.Split(part[10:], ", ")
				}
			}
			groups = append(groups, g)
		}
	}
	_, p1 := fight(groups, 0)
	fmt.Println(p1)
	for boost := 1; ; boost++ {
		if w, u := fight(groups, boost); w == 0 {
			fmt.Println(u)
			break
		}
	}
}
