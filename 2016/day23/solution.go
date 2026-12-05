// Assembunny interpreter with tgl; a peephole fuses the cpy/inc/dec/jnz multiply loop so a=12 runs instantly.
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
	v     int64
}

type Ins struct {
	op   string
	a, b Arg
	n    int // operand count
}

func parseArg(s string) Arg {
	if len(s) == 1 && s[0] >= 'a' && s[0] <= 'd' {
		return Arg{true, int64(s[0] - 'a')}
	}
	v, _ := strconv.ParseInt(s, 10, 64)
	return Arg{false, v}
}

func run(src []Ins, a0 int64) int64 {
	prog := append([]Ins{}, src...)
	var reg [4]int64
	reg[0] = a0
	val := func(x Arg) int64 {
		if x.isReg {
			return reg[x.v]
		}
		return x.v
	}
	fuse := func(pc int) bool {
		if pc+6 > len(prog) {
			return false
		}
		w := prog[pc : pc+6]
		ops := []string{"cpy", "inc", "dec", "jnz", "dec", "jnz"}
		for i, o := range ops {
			if w[i].op != o {
				return false
			}
		}
		x, c := w[0].a, w[0].b
		a, d := w[1].a, w[4].a
		if !(w[2].a == c && w[3].a == c && w[3].b == (Arg{false, -2}) && w[5].a == d && w[5].b == (Arg{false, -5})) {
			return false
		}
		if !(a.isReg && c.isReg && d.isReg && a != c && a != d && c != d && x != d) {
			return false
		}
		reg[a.v] += val(x) * reg[d.v]
		reg[c.v] = 0
		reg[d.v] = 0
		return true
	}
	pc := 0
	for pc >= 0 && pc < len(prog) {
		in := prog[pc]
		if in.op == "cpy" && fuse(pc) {
			pc += 6
			continue
		}
		switch in.op {
		case "cpy":
			if in.b.isReg {
				reg[in.b.v] = val(in.a)
			}
		case "inc":
			if in.a.isReg {
				reg[in.a.v]++
			}
		case "dec":
			if in.a.isReg {
				reg[in.a.v]--
			}
		case "jnz":
			if val(in.a) != 0 {
				pc += int(val(in.b))
				continue
			}
		case "tgl":
			t := pc + int(val(in.a))
			if t >= 0 && t < len(prog) {
				ins := &prog[t]
				if ins.n == 1 {
					if ins.op == "inc" {
						ins.op = "dec"
					} else {
						ins.op = "inc"
					}
				} else if ins.op == "jnz" {
					ins.op = "cpy"
				} else {
					ins.op = "jnz"
				}
			}
		}
		pc++
	}
	return reg[0]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var src []Ins
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Fields(l)
		in := Ins{op: f[0], n: len(f) - 1, a: parseArg(f[1])}
		if len(f) > 2 {
			in.b = parseArg(f[2])
		}
		src = append(src, in)
	}
	fmt.Println(run(src, 7))
	fmt.Println(run(src, 12))
}
