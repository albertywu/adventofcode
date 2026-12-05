// Day 4: matches per card; part 1 = 2^(m-1) points, part 2 = each card wins copies of the next m cards.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var cards []int
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" {
			continue
		}
		parts := strings.Split(strings.Split(line, ":")[1], "|")
		win := map[string]bool{}
		for _, w := range strings.Fields(parts[0]) {
			win[w] = true
		}
		m := 0
		for _, h := range strings.Fields(parts[1]) {
			if win[h] {
				m++
			}
		}
		cards = append(cards, m)
	}
	p1 := 0
	for _, m := range cards {
		if m > 0 {
			p1 += 1 << (m - 1)
		}
	}
	cnt := make([]int, len(cards))
	for i := range cnt {
		cnt[i] = 1
	}
	p2 := 0
	for i, m := range cards {
		for j := i + 1; j <= i+m && j < len(cards); j++ {
			cnt[j] += cnt[i]
		}
		p2 += cnt[i]
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
