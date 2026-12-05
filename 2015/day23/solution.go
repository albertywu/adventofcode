// Straightforward interpreter for the two-register machine; part 2 starts with a=1. Prints register b.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var prog [][]string

func run(a int) int {
	r := map[string]int{"a": a, "b": 0}
	pc := 0
	for pc >= 0 && pc < len(prog) {
		p := prog[pc]
		off := 1
		switch p[0] {
		case "hlf":
			r[p[1]] /= 2
		case "tpl":
			r[p[1]] *= 3
		case "inc":
			r[p[1]]++
		case "jmp":
			off, _ = strconv.Atoi(p[1])
		case "jie":
			if r[p[1]]%2 == 0 {
				off, _ = strconv.Atoi(p[2])
			}
		case "jio":
			if r[p[1]] == 1 {
				off, _ = strconv.Atoi(p[2])
			}
		}
		pc += off
	}
	return r["b"]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	for _, l := range strings.Split(strings.TrimSpace(string(b)), "\n") {
		prog = append(prog, strings.Fields(strings.ReplaceAll(l, ",", "")))
	}
	fmt.Println(run(0))
	fmt.Println(run(1))
}
