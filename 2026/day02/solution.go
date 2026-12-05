// Day 2: ring of 6 colours; sum of clockwise steps, in given order and in greedy furthest-first order.
package main

import (
	"fmt"
	"os"
	"strings"
)

func step(pos, c int) int {
	d := ((c-pos)%6 + 6) % 6
	if d == 0 {
		d = 6
	}
	return d
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	text := strings.TrimSpace(string(data))
	seq := make([]int, len(text))
	for i, ch := range text {
		seq[i] = strings.IndexRune("roygbv", ch)
	}

	pos, total := 0, 0
	for _, c := range seq {
		d := step(pos, c)
		total += d
		pos = (pos + d) % 6
	}
	fmt.Println(total)

	var left [6]int
	for _, c := range seq {
		left[c]++
	}
	pos, total = 0, 0
	for range seq {
		best, bd := -1, 0
		for c := 0; c < 6; c++ {
			if left[c] > 0 && step(pos, c) > bd {
				best, bd = c, step(pos, c)
			}
		}
		left[best]--
		total += bd
		pos = (pos + bd) % 6
	}
	fmt.Println(total)
}
