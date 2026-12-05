// Interpret the register instructions. Part 1: max register at the end; part 2: max value ever held.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func test(a int, cmp string, b int) bool {
	switch cmp {
	case ">":
		return a > b
	case "<":
		return a < b
	case ">=":
		return a >= b
	case "<=":
		return a <= b
	case "==":
		return a == b
	}
	return a != b
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	reg := map[string]int{}
	peak := 0
	for _, line := range strings.Split(string(data), "\n") {
		t := strings.Fields(line)
		if len(t) < 7 {
			continue
		}
		amt, _ := strconv.Atoi(t[2])
		val, _ := strconv.Atoi(t[6])
		if _, ok := reg[t[0]]; !ok {
			reg[t[0]] = 0
		}
		if _, ok := reg[t[4]]; !ok {
			reg[t[4]] = 0
		}
		if test(reg[t[4]], t[5], val) {
			if t[1] == "dec" {
				amt = -amt
			}
			reg[t[0]] += amt
			peak = max(peak, reg[t[0]])
		}
	}
	best := 0
	first := true
	for _, v := range reg {
		if first || v > best {
			best, first = v, false
		}
	}
	fmt.Println(best)
	fmt.Println(peak)
}
