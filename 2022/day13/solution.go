// Day 13: compare nested packets recursively; part 2 sorts all packets with the same comparator.
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strings"
)

func cmp(a, b any) int {
	x, aok := a.(float64)
	y, bok := b.(float64)
	if aok && bok {
		switch {
		case x < y:
			return -1
		case x > y:
			return 1
		}
		return 0
	}
	if aok {
		a = []any{a}
	}
	if bok {
		b = []any{b}
	}
	l, r := a.([]any), b.([]any)
	for i := 0; i < len(l) && i < len(r); i++ {
		if c := cmp(l[i], r[i]); c != 0 {
			return c
		}
	}
	switch {
	case len(l) < len(r):
		return -1
	case len(l) > len(r):
		return 1
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var pk []any
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var v any
		json.Unmarshal([]byte(line), &v)
		pk = append(pk, v)
	}
	p1 := 0
	for i := 0; i < len(pk)/2; i++ {
		if cmp(pk[2*i], pk[2*i+1]) < 0 {
			p1 += i + 1
		}
	}
	// divider packets are marked by counting how many packets sort before them
	d1, d2 := 1, 2 // the dividers themselves occupy +1 / +2
	for _, p := range pk {
		if cmp(p, []any{[]any{2.0}}) < 0 {
			d1++
			d2++
		} else if cmp(p, []any{[]any{6.0}}) < 0 {
			d2++
		}
	}
	fmt.Println(p1)
	fmt.Println(d1 * d2)
}
