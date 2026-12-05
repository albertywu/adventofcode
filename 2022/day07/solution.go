// Walk the terminal log with a stack of running directory sizes; pop on "cd .." to finalize a directory total.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var sizes, stack []int

func pop() {
	s := stack[len(stack)-1]
	stack = stack[:len(stack)-1]
	sizes = append(sizes, s)
	if len(stack) > 0 {
		stack[len(stack)-1] += s
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Split(string(data), "\n") {
		switch {
		case line == "$ cd /":
			stack = []int{0}
		case line == "$ cd ..":
			pop()
		case strings.HasPrefix(line, "$ cd "):
			stack = append(stack, 0)
		case line != "" && line[0] >= '0' && line[0] <= '9':
			n, _ := strconv.Atoi(strings.Fields(line)[0])
			stack[len(stack)-1] += n
		}
	}
	for len(stack) > 0 {
		pop()
	}
	p1 := 0
	for _, s := range sizes {
		if s <= 100000 {
			p1 += s
		}
	}
	need := 30000000 - (70000000 - sizes[len(sizes)-1])
	best := sizes[len(sizes)-1]
	for _, s := range sizes {
		if s >= need && s < best {
			best = s
		}
	}
	fmt.Println(p1)
	fmt.Println(best)
}
