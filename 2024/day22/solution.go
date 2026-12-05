// Part 1: simulate 2000 steps. Part 2: per buyer, record the price at the first occurrence of each 4-change window; sum and take max.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func step(x int) int {
	const mask = 1<<24 - 1
	x = ((x << 6) ^ x) & mask
	x = (x >> 5) ^ x
	return ((x << 11) ^ x) & mask
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	const size = 19 * 19 * 19 * 19
	sums := make([]int, size)
	total := 0
	for _, f := range strings.Fields(string(data)) {
		x, _ := strconv.Atoi(f)
		prev, key := x%10, 0
		seen := make([]bool, size)
		for i := 1; i <= 2000; i++ {
			x = step(x)
			p := x % 10
			key = (key*19 + (p - prev + 9)) % size
			prev = p
			if i >= 4 && !seen[key] {
				seen[key] = true
				sums[key] += p
			}
		}
		total += x
	}
	best := 0
	for _, s := range sums {
		if s > best {
			best = s
		}
	}
	fmt.Println(total)
	fmt.Println(best)
}
