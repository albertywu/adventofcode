// Simulate the jump maze. Part 1: offset always +1 after a jump; part 2: -1 if offset >= 3 else +1.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func run(base []int, strange bool) int {
	j := append([]int(nil), base...)
	pc, steps := 0, 0
	for pc >= 0 && pc < len(j) {
		o := j[pc]
		if strange && o >= 3 {
			j[pc]--
		} else {
			j[pc]++
		}
		pc += o
		steps++
	}
	return steps
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var base []int
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.Atoi(f)
		base = append(base, v)
	}
	fmt.Println(run(base, false))
	fmt.Println(run(base, true))
}
