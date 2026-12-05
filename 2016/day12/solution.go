// Straightforward assembunny interpreter; part 2 starts with register c = 1.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type ins struct {
	op         string
	x, y       int
	xReg, yReg bool
}

func operand(s string) (int, bool) {
	if s[0] >= 'a' && s[0] <= 'd' {
		return int(s[0] - 'a'), true
	}
	v, _ := strconv.Atoi(s)
	return v, false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog []ins
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		w := strings.Fields(l)
		in := ins{op: w[0]}
		in.x, in.xReg = operand(w[1])
		if len(w) > 2 {
			in.y, in.yReg = operand(w[2])
		}
		prog = append(prog, in)
	}
	run := func(c0 int) int {
		r := [4]int{0, 0, c0, 0}
		get := func(v int, reg bool) int {
			if reg {
				return r[v]
			}
			return v
		}
		for pc := 0; pc >= 0 && pc < len(prog); {
			in := prog[pc]
			switch in.op {
			case "cpy":
				r[in.y] = get(in.x, in.xReg)
			case "inc":
				r[in.x]++
			case "dec":
				r[in.x]--
			case "jnz":
				if get(in.x, in.xReg) != 0 {
					pc += get(in.y, in.yReg)
					continue
				}
			}
			pc++
		}
		return r[0]
	}
	fmt.Println(run(0))
	fmt.Println(run(1))
}
