// Opcode machine with a bound instruction pointer. Part 1: run the program to halt.
// Part 2: with r0=1 the program first computes a big target number into a register (init code),
// then loops to sum its divisors. Run until the main loop is entered (ip back at 1), take the
// largest register as the target, and sum its divisors directly.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type ins struct {
	op      string
	a, b, c int
}

func b2i(x bool) int {
	if x {
		return 1
	}
	return 0
}

func execute(i ins, r *[6]int) {
	a, b, c := i.a, i.b, i.c
	switch i.op {
	case "addr":
		r[c] = r[a] + r[b]
	case "addi":
		r[c] = r[a] + b
	case "mulr":
		r[c] = r[a] * r[b]
	case "muli":
		r[c] = r[a] * b
	case "banr":
		r[c] = r[a] & r[b]
	case "bani":
		r[c] = r[a] & b
	case "borr":
		r[c] = r[a] | r[b]
	case "bori":
		r[c] = r[a] | b
	case "setr":
		r[c] = r[a]
	case "seti":
		r[c] = a
	case "gtir":
		r[c] = b2i(a > r[b])
	case "gtri":
		r[c] = b2i(r[a] > b)
	case "gtrr":
		r[c] = b2i(r[a] > r[b])
	case "eqir":
		r[c] = b2i(a == r[b])
	case "eqri":
		r[c] = b2i(r[a] == b)
	case "eqrr":
		r[c] = b2i(r[a] == r[b])
	}
}

func run(prog []ins, ipreg, r0 int, stopAtLoop bool) [6]int {
	r := [6]int{r0}
	ip, steps := 0, 0
	for ip >= 0 && ip < len(prog) {
		if stopAtLoop && ip == 1 && steps > 1 {
			return r
		}
		r[ipreg] = ip
		execute(prog[ip], &r)
		ip = r[ipreg] + 1
		steps++
	}
	return r
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	ipreg, _ := strconv.Atoi(strings.Fields(lines[0])[1])
	var prog []ins
	for _, l := range lines[1:] {
		f := strings.Fields(l)
		if len(f) == 4 {
			a, _ := strconv.Atoi(f[1])
			b, _ := strconv.Atoi(f[2])
			c, _ := strconv.Atoi(f[3])
			prog = append(prog, ins{f[0], a, b, c})
		}
	}
	fmt.Println(run(prog, ipreg, 0, false)[0])
	r := run(prog, ipreg, 1, true)
	n := 0
	for _, v := range r {
		n = max(n, v)
	}
	sum := 0
	for d := 1; d <= n; d++ {
		if n%d == 0 {
			sum += d
		}
	}
	fmt.Println(sum)
}
