// Assembunny interpreter with out; try a = 1, 2, ... and accept the first whose output alternates 0,1 until a machine state repeats.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Arg is a register index (isReg) or an immediate value.
type Arg struct {
	isReg bool
	v     int
}

type Ins struct {
	op   string
	a, b Arg
}

func parseArg(s string) Arg {
	if len(s) == 1 && s[0] >= 'a' && s[0] <= 'd' {
		return Arg{true, int(s[0] - 'a')}
	}
	v, _ := strconv.Atoi(s)
	return Arg{false, v}
}

func signalOk(prog []Ins, a int) bool {
	reg := [4]int{a, 0, 0, 0}
	val := func(x Arg) int {
		if x.isReg {
			return reg[x.v]
		}
		return x.v
	}
	pc, expect := 0, 0
	seen := map[[5]int]bool{}
	for pc >= 0 && pc < len(prog) {
		in := prog[pc]
		switch in.op {
		case "cpy":
			if in.b.isReg {
				reg[in.b.v] = val(in.a)
			}
		case "inc":
			reg[in.a.v]++
		case "dec":
			reg[in.a.v]--
		case "jnz":
			if val(in.a) != 0 {
				pc += val(in.b)
				continue
			}
		case "out":
			if val(in.a) != expect {
				return false
			}
			expect ^= 1
			state := [5]int{pc, reg[0], reg[1], reg[2], reg[3]}
			if seen[state] {
				return true // same state again: the pattern repeats forever
			}
			seen[state] = true
		}
		pc++
	}
	return false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog []Ins
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Fields(l)
		in := Ins{op: f[0], a: parseArg(f[1])}
		if len(f) > 2 {
			in.b = parseArg(f[2])
		}
		prog = append(prog, in)
	}
	a := 1
	for !signalOk(prog, a) {
		a++
	}
	fmt.Println(a)
	fmt.Println("*")
}
