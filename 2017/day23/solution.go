// Part 1: run the coprocessor program and count mul. Part 2: the program counts composites in b, b+step, ..., c;
// run the init prefix with a=1 to get b and c, read the step from the loop's "sub b -N", then count them directly.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var prog [][]string

func val(regs map[string]int, x string) int {
	if n, err := strconv.Atoi(x); err == nil {
		return n
	}
	return regs[x]
}

func run(regs map[string]int, stopPC int) int {
	pc, muls := 0, 0
	for pc >= 0 && pc < len(prog) {
		if pc == stopPC {
			break
		}
		in := prog[pc]
		switch in[0] {
		case "set":
			regs[in[1]] = val(regs, in[2])
		case "sub":
			regs[in[1]] -= val(regs, in[2])
		case "mul":
			regs[in[1]] *= val(regs, in[2])
			muls++
		case "jnz":
			if val(regs, in[1]) != 0 {
				pc += val(regs, in[2])
				continue
			}
		}
		pc++
	}
	return muls
}

func composite(n int) bool {
	for d := 2; d*d <= n; d++ {
		if n%d == 0 {
			return true
		}
	}
	return false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if f := strings.Fields(l); len(f) > 0 {
			prog = append(prog, f)
		}
	}
	fmt.Println(run(map[string]int{}, -1))
	regs := map[string]int{"a": 1}
	run(regs, 8) // the outer loop starts at "set f 1"
	step, _ := strconv.Atoi(prog[len(prog)-2][2])
	step = -step
	count := 0
	for n := regs["b"]; n <= regs["c"]; n += step {
		if composite(n) {
			count++
		}
	}
	fmt.Println(count)
}
