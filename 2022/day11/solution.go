// Monkey business: simulate item throwing. p1: 20 rounds with worry // 3; p2: 10000 rounds, worry kept mod the product of all divisors.
package main

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

type monkey struct {
	items         []int64
	op, arg       string
	div           int64
	toTrue, toFalse int
}

var numRe = regexp.MustCompile(`\d+`)

func nums(s string) []int64 {
	var out []int64
	for _, m := range numRe.FindAllString(s, -1) {
		n, _ := strconv.ParseInt(m, 10, 64)
		out = append(out, n)
	}
	return out
}

func run(monkeys []monkey, mod int64, rounds int, relief bool) int {
	items := make([][]int64, len(monkeys))
	for i, m := range monkeys {
		items[i] = append([]int64{}, m.items...)
	}
	count := make([]int, len(monkeys))
	for r := 0; r < rounds; r++ {
		for i, m := range monkeys {
			for _, w := range items[i] {
				v := w
				if m.arg != "old" {
					v, _ = strconv.ParseInt(m.arg, 10, 64)
				}
				if m.op == "*" {
					w *= v
				} else {
					w += v
				}
				if relief {
					w /= 3
				} else {
					w %= mod
				}
				to := m.toFalse
				if w%m.div == 0 {
					to = m.toTrue
				}
				items[to] = append(items[to], w)
			}
			count[i] += len(items[i])
			items[i] = items[i][:0]
		}
	}
	sort.Sort(sort.Reverse(sort.IntSlice(count)))
	return count[0] * count[1]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var monkeys []monkey
	mod := int64(1)
	for _, block := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		lines := strings.Split(block, "\n")
		f := strings.Fields(strings.Split(lines[2], "=")[1])
		m := monkey{items: nums(lines[1]), op: f[1], arg: f[2], div: nums(lines[3])[0],
			toTrue: int(nums(lines[4])[0]), toFalse: int(nums(lines[5])[0])}
		mod *= m.div
		monkeys = append(monkeys, m)
	}
	fmt.Println(run(monkeys, mod, 20, true))
	fmt.Println(run(monkeys, mod, 10000, false))
}
