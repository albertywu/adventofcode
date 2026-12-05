// Day 8: tiny VM (acc/jmp/nop). Part 1: acc at first repeated instruction. Part 2: flip one jmp/nop so it terminates.
package main

import (
	"fmt"
	"os"
	"strings"
)

type ins struct {
	op string
	a  int
}

func run(p []ins) (int, bool) {
	acc, pc := 0, 0
	seen := make([]bool, len(p))
	for pc >= 0 && pc < len(p) && !seen[pc] {
		seen[pc] = true
		switch p[pc].op {
		case "acc":
			acc += p[pc].a
			pc++
		case "jmp":
			pc += p[pc].a
		default:
			pc++
		}
	}
	return acc, pc == len(p)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog []ins
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		var i ins
		fmt.Sscanf(l, "%s %d", &i.op, &i.a)
		prog = append(prog, i)
	}
	acc, _ := run(prog)
	fmt.Println(acc)
	for i, in := range prog {
		if in.op == "acc" {
			continue
		}
		p := append([]ins(nil), prog...)
		if in.op == "jmp" {
			p[i].op = "nop"
		} else {
			p[i].op = "jmp"
		}
		if acc, ok := run(p); ok {
			fmt.Println(acc)
			break
		}
	}
}
