// The input program is a hash loop that halts once r0 equals r3 at the single `eqrr 3 0 1` check
// (the only use of r0). Decompiled, with constants read from the input (seed = instruction 7,
// multiplier = instruction 11), each round is:
//   r4 = r3 | 65536; r3 = seed
//   repeat: r3 = ((r3 + (r4 & 255)) & 0xFFFFFF) * mult & 0xFFFFFF; stop if r4 < 256; r4 >>= 8
// The instruction 17-27 loop is just r4 //= 256, so it is replaced by a shift.
// Part 1: r3 at the first check (halts fastest). Part 2: last new r3 before the values repeat
// (halts after the most steps).
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog [][]string
	for i, l := range strings.Split(string(data), "\n") {
		if i > 0 && strings.TrimSpace(l) != "" {
			prog = append(prog, strings.Fields(l))
		}
	}
	if prog[7][0] != "seti" || prog[11][0] != "muli" || prog[28][0] != "eqrr" {
		panic("unexpected program")
	}
	seed, _ := strconv.Atoi(prog[7][1])
	mult, _ := strconv.Atoi(prog[11][2])
	r3, first, last := 0, -1, -1
	seen := map[int]bool{}
	for {
		r4 := r3 | 65536
		r3 = seed
		for {
			r3 = (((r3 + (r4 & 255)) & 0xFFFFFF) * mult) & 0xFFFFFF
			if r4 < 256 {
				break
			}
			r4 >>= 8
		}
		if first < 0 {
			first = r3
		}
		if seen[r3] {
			break
		}
		seen[r3] = true
		last = r3
	}
	fmt.Println(first)
	fmt.Println(last)
}
