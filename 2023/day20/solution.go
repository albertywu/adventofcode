// Day 20: simulate pulses. Part 2: rx is fed by one conjunction; each of its inputs goes high on a fixed cycle, so answer = LCM of those first-high press counts.
package main

import (
	"fmt"
	"os"
	"strings"
)

var mods = map[string][]string{}
var kind = map[string]byte{}
var inputs = map[string][]string{}

type pulse struct {
	src, dst string
	high     bool
}

func run(presses int, watch map[string]bool) ([2]int, map[string]int) {
	state := map[string]bool{}
	mem := map[string]map[string]bool{}
	for n, t := range kind {
		if t == '&' {
			mem[n] = map[string]bool{}
			for _, i := range inputs[n] {
				mem[n][i] = false
			}
		}
	}
	var counts [2]int
	first := map[string]int{}
	for press := 1; press <= presses; press++ {
		q := []pulse{{"button", "broadcaster", false}}
		for h := 0; h < len(q); h++ {
			p := q[h]
			if p.high {
				counts[1]++
				if _, seen := first[p.src]; watch[p.src] && !seen {
					first[p.src] = press
				}
			} else {
				counts[0]++
			}
			var out bool
			switch kind[p.dst] {
			case 'b':
				out = p.high
			case '%':
				if p.high {
					continue
				}
				state[p.dst] = !state[p.dst]
				out = state[p.dst]
			case '&':
				mem[p.dst][p.src] = p.high
				out = false
				for _, v := range mem[p.dst] {
					if !v {
						out = true
					}
				}
			default:
				continue
			}
			for _, o := range mods[p.dst] {
				q = append(q, pulse{p.dst, o, out})
			}
		}
	}
	return counts, first
}

func gcd(a, b int64) int64 {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		parts := strings.Split(line, " -> ")
		name, t := parts[0], byte('b')
		if name[0] == '%' || name[0] == '&' {
			t = name[0]
			name = name[1:]
		}
		mods[name] = strings.Split(parts[1], ", ")
		kind[name] = t
	}
	for n, outs := range mods {
		for _, o := range outs {
			inputs[o] = append(inputs[o], n)
		}
	}
	c, _ := run(1000, nil)
	fmt.Println(c[0] * c[1])
	watch := map[string]bool{}
	for _, n := range inputs[inputs["rx"][0]] {
		watch[n] = true
	}
	_, first := run(100000, watch)
	var l int64 = 1
	for _, v := range first {
		l = l / gcd(l, int64(v)) * int64(v)
	}
	fmt.Println(l)
}
