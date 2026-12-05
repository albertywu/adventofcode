// Day 7: key = (hand type from sorted card counts, card ranks). Part 2: J is a weak joker added to the biggest group.
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

type hand struct {
	counts []int
	ranks  []int
	bid    int
}

func cmp(a, b hand) int {
	for i := 0; i < max(len(a.counts), len(b.counts)); i++ {
		x, y := -1, -1
		if i < len(a.counts) {
			x = a.counts[i]
		}
		if i < len(b.counts) {
			y = b.counts[i]
		}
		if x != y {
			return x - y
		}
	}
	return slices.Compare(a.ranks, b.ranks)
}

func score(rows [][2]string, order string, joker bool) int {
	var hs []hand
	for _, r := range rows {
		c := map[rune]int{}
		for _, x := range r[0] {
			c[x]++
		}
		j := 0
		if joker {
			j = c['J']
			delete(c, 'J')
		}
		counts := []int{0}
		for _, v := range c {
			counts = append(counts, v)
		}
		slices.SortFunc(counts, func(a, b int) int { return b - a })
		counts[0] += j
		var ranks []int
		for _, x := range r[0] {
			ranks = append(ranks, strings.IndexRune(order, x))
		}
		bid, _ := strconv.Atoi(r[1])
		hs = append(hs, hand{counts, ranks, bid})
	}
	slices.SortFunc(hs, cmp)
	s := 0
	for i, h := range hs {
		s += (i + 1) * h.bid
	}
	return s
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var rows [][2]string
	for _, l := range strings.Split(string(data), "\n") {
		if f := strings.Fields(l); len(f) == 2 {
			rows = append(rows, [2]string{f[0], f[1]})
		}
	}
	fmt.Println(score(rows, "23456789TJQKA", false))
	fmt.Println(score(rows, "J23456789TQKA", true))
}
