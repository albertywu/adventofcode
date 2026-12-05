// Day 19: DFS over "which robot to build next" (skipping idle minutes), capping robot counts at the max useful
// per resource and pruning with an optimistic geode bound.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func cdiv(a, b int) int {
	if a <= 0 {
		return 0
	}
	return (a + b - 1) / b
}

func solve(bp []int, minutes int) int {
	oreO, clayO, obsO, obsC, geoO, geoB := bp[1], bp[2], bp[3], bp[4], bp[5], bp[6]
	maxOre := max(oreO, clayO, obsO, geoO)
	best := 0
	var dfs func(t, ore, clay, obs, rOre, rClay, rObs, geodes int)
	dfs = func(t, ore, clay, obs, rOre, rClay, rObs, geodes int) {
		if geodes > best {
			best = geodes
		}
		if geodes+t*(t-1)/2 <= best {
			return
		}
		if rObs > 0 {
			w := max(cdiv(geoO-ore, rOre), cdiv(geoB-obs, rObs)) + 1
			if w < t {
				dfs(t-w, ore+rOre*w-geoO, clay+rClay*w, obs+rObs*w-geoB, rOre, rClay, rObs, geodes+t-w)
			}
		}
		if rClay > 0 && rObs < obsC {
			w := max(cdiv(obsO-ore, rOre), cdiv(obsC-clay, rClay)) + 1
			if w < t-1 {
				dfs(t-w, ore+rOre*w-obsO, clay+rClay*w-obsC, obs+rObs*w, rOre, rClay, rObs+1, geodes)
			}
		}
		if rClay < obsC {
			w := cdiv(clayO-ore, rOre) + 1
			if w < t-2 {
				dfs(t-w, ore+rOre*w-clayO, clay+rClay*w, obs+rObs*w, rOre, rClay+1, rObs, geodes)
			}
		}
		if rOre < maxOre {
			w := cdiv(oreO-ore, rOre) + 1
			if w < t-1 {
				dfs(t-w, ore+rOre*w-oreO, clay+rClay*w, obs+rObs*w, rOre+1, rClay, rObs, geodes)
			}
		}
	}
	dfs(minutes, 0, 0, 0, 1, 0, 0, 0)
	return best
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	var bps [][]int
	for _, chunk := range strings.Split(string(data), "Blueprint")[1:] {
		var v []int
		for _, s := range re.FindAllString(chunk, -1) {
			n, _ := strconv.Atoi(s)
			v = append(v, n)
		}
		bps = append(bps, v)
	}
	p1 := 0
	for _, bp := range bps {
		p1 += bp[0] * solve(bp, 24)
	}
	fmt.Println(p1)
	p2 := 1
	for i := 0; i < 3 && i < len(bps); i++ {
		p2 *= solve(bps[i], 32)
	}
	fmt.Println(p2)
}
