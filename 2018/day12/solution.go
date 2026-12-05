// Keep the plant pattern as (offset, trimmed string); once the pattern stops changing shape it just drifts, so extrapolate.
package main

import (
	"fmt"
	"os"
	"strings"
)

var init0 string
var rules = map[string]bool{}

func trim(off int, s string) (int, string) {
	t := strings.TrimLeft(s, ".")
	return off + len(s) - len(t), strings.TrimRight(t, ".")
}

func total(off int, s string) int64 {
	var t int64
	for i, c := range s {
		if c == '#' {
			t += int64(off + i)
		}
	}
	return t
}

func after(gens int64) int64 {
	off, s := trim(0, init0)
	for g := int64(0); g < gens; g++ {
		p := "...." + s + "...."
		var nb strings.Builder
		for i := 0; i+5 <= len(p); i++ {
			if rules[p[i:i+5]] {
				nb.WriteByte('#')
			} else {
				nb.WriteByte('.')
			}
		}
		noff, ns := trim(off-2, nb.String())
		if ns == s { // same shape: it only slides by (noff - off) each generation
			return total(noff, ns) + int64(strings.Count(ns, "#"))*int64(noff-off)*(gens-g-1)
		}
		off, s = noff, ns
	}
	return total(off, s)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	init0 = strings.TrimSpace(strings.Split(lines[0], ": ")[1])
	for _, l := range lines[2:] {
		l = strings.TrimSpace(l)
		if strings.HasSuffix(l, "#") && len(l) >= 5 {
			rules[l[:5]] = true
		}
	}
	fmt.Println(after(20))
	fmt.Println(after(50000000000))
}
