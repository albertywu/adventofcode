// Day 14: ORE needed for n FUEL via demand propagation with leftovers; part 2 binary-searches n for 1e12 ORE.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type term struct {
	n    int64
	name string
}
type reaction struct {
	q   int64
	ins []term
}

var rx = map[string]reaction{}

func parseTerm(s string) term {
	f := strings.Fields(s)
	n, _ := strconv.ParseInt(f[0], 10, 64)
	return term{n, f[1]}
}

func oreFor(fuel int64) int64 {
	need := map[string]int64{"FUEL": fuel}
	var ore int64
	todo := []string{"FUEL"}
	for len(todo) > 0 {
		c := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		n := need[c]
		if n <= 0 {
			continue
		}
		if c == "ORE" {
			ore += n
			need[c] = 0
			continue
		}
		r := rx[c]
		runs := (n + r.q - 1) / r.q
		need[c] = n - runs*r.q // leftover stays as negative demand
		for _, t := range r.ins {
			need[t.name] += t.n * runs
			todo = append(todo, t.name)
		}
	}
	return ore
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		parts := strings.Split(line, " => ")
		out := parseTerm(parts[1])
		var ins []term
		for _, t := range strings.Split(parts[0], ", ") {
			ins = append(ins, parseTerm(t))
		}
		rx[out.name] = reaction{out.n, ins}
	}
	const limit = int64(1000000000000)
	fmt.Println(oreFor(1))
	lo, hi := int64(1), int64(1)
	for oreFor(hi) <= limit {
		hi *= 2
	}
	for lo < hi {
		mid := (lo + hi + 1) / 2
		if oreFor(mid) <= limit {
			lo = mid
		} else {
			hi = mid - 1
		}
	}
	fmt.Println(lo)
}
