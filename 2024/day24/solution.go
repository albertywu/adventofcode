// Simulate gates by memoised evaluation. Part 2: find wires violating ripple-carry adder rules.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type gate struct{ a, op, b, c string }

var vals = map[string]int64{}
var byOut = map[string]gate{}

func ev(w string) int64 {
	if v, ok := vals[w]; ok {
		return v
	}
	g := byOut[w]
	x, y := ev(g.a), ev(g.b)
	var r int64
	switch g.op {
	case "AND":
		r = x & y
	case "OR":
		r = x | y
	default:
		r = x ^ y
	}
	vals[w] = r
	return r
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	for _, l := range strings.Split(parts[0], "\n") {
		kv := strings.Split(l, ": ")
		v, _ := strconv.Atoi(kv[1])
		vals[kv[0]] = int64(v)
	}
	var gates []gate
	for _, l := range strings.Split(parts[1], "\n") {
		f := strings.Fields(l)
		g := gate{f[0], f[1], f[2], f[4]}
		gates = append(gates, g)
		byOut[g.c] = g
	}
	var zs []string
	for w := range byOut {
		if w[0] == 'z' {
			zs = append(zs, w)
		}
	}
	sort.Strings(zs)
	var r int64
	for _, z := range zs {
		n, _ := strconv.Atoi(z[1:])
		r |= ev(z) << n
	}
	fmt.Println(r)
	last := zs[len(zs)-1]
	xy := func(w string) bool { return w[0] == 'x' || w[0] == 'y' }
	first := func(a, b string) bool { return (a == "x00" && b == "y00") || (a == "y00" && b == "x00") }
	bad := map[string]bool{}
	for _, g := range gates {
		hasXor, hasOr := false, false
		for _, h := range gates {
			if h.a == g.c || h.b == g.c {
				hasXor = hasXor || h.op == "XOR"
				hasOr = hasOr || h.op == "OR"
			}
		}
		if g.c[0] == 'z' && g.c != last && g.op != "XOR" {
			bad[g.c] = true
		}
		if g.op == "XOR" && !xy(g.a) && g.c[0] != 'z' {
			bad[g.c] = true
		}
		if g.op == "XOR" && xy(g.a) && !first(g.a, g.b) && !hasXor {
			bad[g.c] = true
		}
		if g.op == "AND" && !first(g.a, g.b) && !hasOr {
			bad[g.c] = true
		}
	}
	if byOut[last].op != "OR" {
		bad[last] = true
	}
	var out []string
	for w := range bad {
		out = append(out, w)
	}
	sort.Strings(out)
	fmt.Println(strings.Join(out, ","))
}
