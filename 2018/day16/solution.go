// Part 1: count samples matching >=3 of the 16 opcodes. Part 2: resolve opcode numbers by
// elimination over the samples, then run the test program and report register 0.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type regs [4]int

func run(op int, a, b, c int, r regs) regs {
	var v int
	b2i := func(x bool) int {
		if x {
			return 1
		}
		return 0
	}
	switch op {
	case 0:
		v = r[a] + r[b]
	case 1:
		v = r[a] + b
	case 2:
		v = r[a] * r[b]
	case 3:
		v = r[a] * b
	case 4:
		v = r[a] & r[b]
	case 5:
		v = r[a] & b
	case 6:
		v = r[a] | r[b]
	case 7:
		v = r[a] | b
	case 8:
		v = r[a]
	case 9:
		v = a
	case 10:
		v = b2i(a > r[b])
	case 11:
		v = b2i(r[a] > b)
	case 12:
		v = b2i(r[a] > r[b])
	case 13:
		v = b2i(a == r[b])
	case 14:
		v = b2i(r[a] == b)
	default:
		v = b2i(r[a] == r[b])
	}
	r[c] = v
	return r
}

var numRe = regexp.MustCompile(`\d+`)

func nums(s string) []int {
	var out []int
	for _, m := range numRe.FindAllString(s, -1) {
		n, _ := strconv.Atoi(m)
		out = append(out, n)
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	// possible[n] is a bitmask over the 16 internal opcode ids (0..15 in manual order)
	var possible [16]int
	for n := range possible {
		possible[n] = 0xFFFF
	}
	i, p1 := 0, 0
	for i < len(lines) && strings.HasPrefix(lines[i], "Before") {
		bf, in, af := nums(lines[i]), nums(lines[i+1]), nums(lines[i+2])
		var before, after regs
		copy(before[:], bf)
		copy(after[:], af)
		mask, cnt := 0, 0
		for op := 0; op < 16; op++ {
			if run(op, in[1], in[2], in[3], before) == after {
				mask |= 1 << op
				cnt++
			}
		}
		if cnt >= 3 {
			p1++
		}
		possible[in[0]] &= mask
		i += 4
	}
	var mapping [16]int
	done := 0
	var assigned [16]bool
	for done < 16 {
		for n := 0; n < 16; n++ {
			m := possible[n]
			if !assigned[n] && m != 0 && m&(m-1) == 0 {
				op := 0
				for m>>op != 1 {
					op++
				}
				mapping[n] = op
				assigned[n] = true
				done++
				for k := range possible {
					possible[k] &^= 1 << op
				}
				break
			}
		}
	}
	var r regs
	for _, l := range lines[i:] {
		if strings.TrimSpace(l) == "" {
			continue
		}
		in := nums(l)
		r = run(mapping[in[0]], in[1], in[2], in[3], r)
	}
	fmt.Println(p1)
	fmt.Println(r[0])
}
