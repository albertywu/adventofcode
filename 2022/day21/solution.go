// Day 21: evaluate the monkey expression tree; for part 2 find the branch of root that depends on "humn" and invert
// each operation on the way down to solve for humn.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type monkey struct {
	isNum bool
	val   int64
	l, r  string
	op    string
}

var monkeys = map[string]monkey{}

func ev(n string) int64 {
	m := monkeys[n]
	if m.isNum {
		return m.val
	}
	a, b := ev(m.l), ev(m.r)
	switch m.op {
	case "+":
		return a + b
	case "-":
		return a - b
	case "*":
		return a * b
	}
	return a / b
}

func hasHumn(n string) bool {
	if n == "humn" {
		return true
	}
	m := monkeys[n]
	return !m.isNum && (hasHumn(m.l) || hasHumn(m.r))
}

func solve(n string, target int64) int64 {
	if n == "humn" {
		return target
	}
	m := monkeys[n]
	if hasHumn(m.l) {
		v := ev(m.r)
		switch m.op {
		case "+":
			return solve(m.l, target-v)
		case "-":
			return solve(m.l, target+v)
		case "*":
			return solve(m.l, target/v)
		}
		return solve(m.l, target*v)
	}
	v := ev(m.l)
	switch m.op {
	case "+":
		return solve(m.r, target-v)
	case "-":
		return solve(m.r, v-target)
	case "*":
		return solve(m.r, target/v)
	}
	return solve(m.r, v/target)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		parts := strings.SplitN(strings.TrimSpace(line), ": ", 2)
		t := strings.Fields(parts[1])
		if len(t) == 1 {
			v, _ := strconv.ParseInt(t[0], 10, 64)
			monkeys[parts[0]] = monkey{isNum: true, val: v}
		} else {
			monkeys[parts[0]] = monkey{l: t[0], op: t[1], r: t[2]}
		}
	}
	fmt.Println(ev("root"))
	root := monkeys["root"]
	if hasHumn(root.l) {
		fmt.Println(solve(root.l, ev(root.r)))
	} else {
		fmt.Println(solve(root.r, ev(root.l)))
	}
}
