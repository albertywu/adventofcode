// BFS over states canonicalised as (elevator, sorted (generator floor, chip floor) pairs), since elements are interchangeable.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func encode(e int, codes []int) uint64 {
	c := append([]int(nil), codes...)
	sort.Ints(c)
	k := uint64(e) << 60
	for i, v := range c {
		k |= uint64(v) << (4 * uint(i))
	}
	return k
}

func solve(start []int) int {
	n := len(start)
	goalCodes := make([]int, n)
	for i := range goalCodes {
		goalCodes[i] = 15
	}
	goal := encode(3, goalCodes)
	s := encode(0, start)
	seen := map[uint64]bool{s: true}
	level := []uint64{s}
	for d := 0; len(level) > 0; d++ {
		var next []uint64
		for _, k := range level {
			if k == goal {
				return d
			}
			e := int(k >> 60)
			flat := make([]int, 2*n)
			for i := 0; i < n; i++ {
				c := int(k>>(4*uint(i))) & 15
				flat[2*i], flat[2*i+1] = c>>2, c&3
			}
			var here []int
			for i, f := range flat {
				if f == e {
					here = append(here, i)
				}
			}
			var moves [][]int
			for a, i := range here {
				moves = append(moves, []int{i})
				for _, j := range here[a+1:] {
					moves = append(moves, []int{i, j})
				}
			}
			for _, ne := range []int{e - 1, e + 1} {
				if ne < 0 || ne > 3 {
					continue
				}
				for _, m := range moves {
					nf := append([]int(nil), flat...)
					for _, i := range m {
						nf[i] = ne
					}
					nc := make([]int, n)
					var gens [4]bool
					for i := 0; i < n; i++ {
						nc[i] = nf[2*i]*4 + nf[2*i+1]
						gens[nf[2*i]] = true
					}
					ok := true
					for i := 0; i < n; i++ {
						if nf[2*i] != nf[2*i+1] && gens[nf[2*i+1]] {
							ok = false
							break
						}
					}
					if !ok {
						continue
					}
					nk := encode(ne, nc)
					if !seen[nk] {
						seen[nk] = true
						next = append(next, nk)
					}
				}
			}
		}
		level = next
	}
	return -1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	gen, chip := map[string]int{}, map[string]int{}
	var names []string
	for f, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		w := strings.Fields(strings.NewReplacer(",", "", ".", "").Replace(line))
		for i, x := range w {
			if x == "generator" {
				gen[w[i-1]] = f
				names = append(names, w[i-1])
			} else if x == "microchip" {
				chip[strings.TrimSuffix(w[i-1], "-compatible")] = f
			}
		}
	}
	var base []int
	for _, e := range names {
		base = append(base, gen[e]*4+chip[e])
	}
	fmt.Println(solve(base))
	fmt.Println(solve(append(base, 0, 0)))
}
