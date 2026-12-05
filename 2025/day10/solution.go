// Part 1: min XOR-subset of buttons. Part 2: parity halving: f(t) = min over button subsets S whose
// effect matches t mod 2 (and <= t) of |S| + 2*f((t - effect(S)) / 2), memoized.
package main

import (
	"fmt"
	"math/bits"
	"os"
	"regexp"
	"strconv"
	"strings"
)

const INF = 1000000000

type vec [10]int32
type sub struct {
	cnt int
	eff vec
}

func nums(s string) []int {
	var r []int
	for _, p := range strings.Split(s, ",") {
		v, _ := strconv.Atoi(p)
		r = append(r, v)
	}
	return r
}

func solve1(diag string, btns [][]int) int {
	target := 0
	for i, c := range diag {
		if c == '#' {
			target |= 1 << i
		}
	}
	masks := make([]int, len(btns))
	for i, b := range btns {
		for _, x := range b {
			masks[i] |= 1 << x
		}
	}
	best := INF
	for m := 0; m < 1<<len(masks); m++ {
		v := 0
		for i := range masks {
			if m>>i&1 == 1 {
				v ^= masks[i]
			}
		}
		if v == target && bits.OnesCount(uint(m)) < best {
			best = bits.OnesCount(uint(m))
		}
	}
	return best
}

func solve2(btns [][]int, goal []int) int {
	byParity := map[vec][]sub{}
	for m := 0; m < 1<<len(btns); m++ {
		var s sub
		for i, b := range btns {
			if m>>i&1 == 1 {
				s.cnt++
				for _, x := range b {
					s.eff[x]++
				}
			}
		}
		var key vec
		for i := range key {
			key[i] = s.eff[i] & 1
		}
		byParity[key] = append(byParity[key], s)
	}
	memo := map[vec]int{}
	var f func(t vec) int
	f = func(t vec) int {
		if t == (vec{}) {
			return 0
		}
		if v, ok := memo[t]; ok {
			return v
		}
		var key vec
		for i := range key {
			key[i] = t[i] & 1
		}
		best := INF
		for _, s := range byParity[key] {
			ok := true
			var r vec
			for i := range t {
				if s.eff[i] > t[i] {
					ok = false
					break
				}
				r[i] = (t[i] - s.eff[i]) / 2
			}
			if !ok {
				continue
			}
			if v := f(r); v < INF && s.cnt+2*v < best {
				best = s.cnt + 2*v
			}
		}
		memo[t] = best
		return best
	}
	var t vec
	for i, g := range goal {
		t[i] = int32(g)
	}
	return f(t)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	reD := regexp.MustCompile(`\[([.#]+)\]`)
	reB := regexp.MustCompile(`\(([\d,]+)\)`)
	reG := regexp.MustCompile(`\{([\d,]+)\}`)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		diag := reD.FindStringSubmatch(line)[1]
		var btns [][]int
		for _, m := range reB.FindAllStringSubmatch(line, -1) {
			btns = append(btns, nums(m[1]))
		}
		goal := nums(reG.FindStringSubmatch(line)[1])
		p1 += solve1(diag, btns)
		p2 += solve2(btns, goal)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
