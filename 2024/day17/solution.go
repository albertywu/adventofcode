// Part 1: interpreter. Part 2: the program consumes A three bits per loop, so build A from the
// most significant octal digit down, keeping candidates whose output equals the program's tail.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

var prog []int
var b0, c0 int64

func run(a, b, c int64) []int {
	var out []int
	ip := 0
	for ip+1 < len(prog) {
		op, arg := prog[ip], prog[ip+1]
		combo := [8]int64{0, 1, 2, 3, a, b, c, 0}[arg]
		ip += 2
		switch op {
		case 0:
			a >>= combo
		case 1:
			b ^= int64(arg)
		case 2:
			b = combo & 7
		case 3:
			if a != 0 {
				ip = arg
			}
		case 4:
			b ^= c
		case 5:
			out = append(out, int(combo&7))
		case 6:
			b = a >> combo
		case 7:
			c = a >> combo
		}
	}
	return out
}

func equal(x, y []int) bool {
	if len(x) != len(y) {
		return false
	}
	for i := range x {
		if x[i] != y[i] {
			return false
		}
	}
	return true
}

func search(a int64, i int) (int64, bool) {
	if i < 0 {
		return a, true
	}
	for k := int64(0); k < 8; k++ {
		cand := a*8 + k
		if cand != 0 && equal(run(cand, b0, c0), prog[i:]) {
			if r, ok := search(cand, i-1); ok {
				return r, true
			}
		}
	}
	return 0, false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	text := string(data)
	var regs []int64
	for _, m := range regexp.MustCompile(`Register [ABC]: (\d+)`).FindAllStringSubmatch(text, -1) {
		v, _ := strconv.ParseInt(m[1], 10, 64)
		regs = append(regs, v)
	}
	b0, c0 = regs[1], regs[2]
	for _, s := range strings.Split(regexp.MustCompile(`Program: ([\d,]+)`).FindStringSubmatch(text)[1], ",") {
		v, _ := strconv.Atoi(s)
		prog = append(prog, v)
	}
	var parts []string
	for _, v := range run(regs[0], b0, c0) {
		parts = append(parts, strconv.Itoa(v))
	}
	fmt.Println(strings.Join(parts, ","))
	if r, ok := search(0, len(prog)-1); ok {
		fmt.Println(r)
	} else {
		fmt.Println(-1)
	}
}
