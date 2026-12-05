// Simulate bots: hand out chips, any bot holding two chips fires per its low/high rule until none can.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type target struct {
	kind string
	id   int
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	chips := map[int][]int{}
	rules := map[int][2]target{}
	out := map[int]int{}
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		w := strings.Fields(l)
		if w[0] == "value" {
			v, _ := strconv.Atoi(w[1])
			b, _ := strconv.Atoi(w[5])
			chips[b] = append(chips[b], v)
		} else {
			b, _ := strconv.Atoi(w[1])
			a, _ := strconv.Atoi(w[6])
			c, _ := strconv.Atoi(w[11])
			rules[b] = [2]target{{w[5], a}, {w[10], c}}
		}
	}
	var stack []int
	for b, c := range chips {
		if len(c) == 2 {
			stack = append(stack, b)
		}
	}
	give := func(t target, v int) {
		if t.kind == "output" {
			out[t.id] = v
			return
		}
		chips[t.id] = append(chips[t.id], v)
		if len(chips[t.id]) == 2 {
			stack = append(stack, t.id)
		}
	}
	p1 := -1
	for len(stack) > 0 {
		b := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		lo, hi := chips[b][0], chips[b][1]
		if lo > hi {
			lo, hi = hi, lo
		}
		chips[b] = nil
		if lo == 17 && hi == 61 {
			p1 = b
		}
		r := rules[b]
		give(r[0], lo)
		give(r[1], hi)
	}
	fmt.Println(p1)
	fmt.Println(out[0] * out[1] * out[2])
}
