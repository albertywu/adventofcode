// Day 7: memoized recursive evaluation of the wire graph; part 2 overrides wire b with part 1's a.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var rules = map[string][]string{}

func solve(overrides map[string]uint16) uint16 {
	cache := map[string]uint16{}
	for k, v := range overrides {
		cache[k] = v
	}
	var val func(x string) uint16
	val = func(x string) uint16 {
		if n, err := strconv.Atoi(x); err == nil {
			return uint16(n)
		}
		if v, ok := cache[x]; ok {
			return v
		}
		t := rules[x]
		var r uint16
		switch len(t) {
		case 1:
			r = val(t[0])
		case 2:
			r = ^val(t[1])
		default:
			a, b := val(t[0]), val(t[2])
			switch t[1] {
			case "AND":
				r = a & b
			case "OR":
				r = a | b
			case "LSHIFT":
				r = a << b
			default:
				r = a >> b
			}
		}
		cache[x] = r
		return r
	}
	return val("a")
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	for _, line := range strings.Split(string(b), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		parts := strings.Split(strings.TrimSpace(line), " -> ")
		rules[parts[1]] = strings.Fields(parts[0])
	}
	a := solve(nil)
	fmt.Println(a)
	fmt.Println(solve(map[string]uint16{"b": a}))
}
