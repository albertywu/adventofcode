// Every instruction maps acc -> sign*acc + offset, optionally only when acc < Y or acc > Y.
// Part 1: run the program on 2026.
// Part 2: count every start value that ends at 2026. Work backwards from the set {2026},
// kept as sorted, merged integer intervals: the values an instruction sends into S are the
// condition-true values whose image lands in S, plus the condition-false values already in
// S. Each step is a bijection or an intersection, so the intervals stay finite.
package main

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

const item = 2026

var line = regexp.MustCompile(`^acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc ([<>]) (-?\d+))?$`)

type ins struct {
	sign, off int64
	op        string // "", "<" or ">"
	y         int64
}

func parse(path string) []ins {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	var prog []ins
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		m := line.FindStringSubmatch(l)
		if m == nil {
			panic("bad line: " + l)
		}
		var in ins
		if m[1] != "" {
			in.sign = 1
			in.off, _ = strconv.ParseInt(m[1], 10, 64)
		} else {
			in.sign = -1
			in.off, _ = strconv.ParseInt(m[2], 10, 64)
		}
		in.op = m[3]
		if m[4] != "" {
			in.y, _ = strconv.ParseInt(m[4], 10, 64)
		}
		prog = append(prog, in)
	}
	return prog
}

func (in ins) applies(acc int64) bool {
	return in.op == "" || (in.op == "<" && acc < in.y) || (in.op == ">" && acc > in.y)
}

func run(prog []ins, acc int64) int64 {
	for _, in := range prog {
		if in.applies(acc) {
			acc = in.sign*acc + in.off
		}
	}
	return acc
}

// clip intersects [lo, hi] with the values where the condition is `want`.
func clip(lo, hi int64, in ins, want bool) (int64, int64, bool) {
	if in.op == "" {
		return lo, hi, want
	}
	if (in.op == "<") == want {
		lim := in.y
		if in.op == "<" {
			lim--
		}
		if lim < hi {
			hi = lim
		}
	} else {
		lim := in.y
		if in.op == ">" {
			lim++
		}
		if lim > lo {
			lo = lim
		}
	}
	return lo, hi, lo <= hi
}

func merge(ivs [][2]int64) [][2]int64 {
	sort.Slice(ivs, func(a, b int) bool {
		return ivs[a][0] < ivs[b][0] || (ivs[a][0] == ivs[b][0] && ivs[a][1] < ivs[b][1])
	})
	var out [][2]int64
	for _, iv := range ivs {
		if n := len(out); n > 0 && iv[0] <= out[n-1][1]+1 {
			if iv[1] > out[n-1][1] {
				out[n-1][1] = iv[1]
			}
		} else {
			out = append(out, iv)
		}
	}
	return out
}

func preimages(prog []ins, target int64) [][2]int64 {
	s := [][2]int64{{target, target}}
	for i := len(prog) - 1; i >= 0; i-- {
		in := prog[i]
		var nxt [][2]int64
		for _, iv := range s {
			a, b := (iv[0]-in.off)*in.sign, (iv[1]-in.off)*in.sign // values mapped into iv
			if a > b {
				a, b = b, a
			}
			if lo, hi, ok := clip(a, b, in, true); ok {
				nxt = append(nxt, [2]int64{lo, hi})
			}
			if lo, hi, ok := clip(iv[0], iv[1], in, false); ok {
				nxt = append(nxt, [2]int64{lo, hi})
			}
		}
		s = merge(nxt)
	}
	return s
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	prog := parse(path)
	fmt.Println(run(prog, item))
	var total int64
	for _, iv := range preimages(prog, item) {
		total += iv[1] - iv[0] + 1
	}
	fmt.Println(total)
}
