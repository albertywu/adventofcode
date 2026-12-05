// Sort records, build per-guard minute histograms of sleep, then pick by total sleep (1) and by peak minute (2).
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func best(hist map[int]*[60]int, score func(*[60]int) int) int {
	bg, bs := -1, -1
	for g, h := range hist {
		if s := score(h); s > bs {
			bs, bg = s, g
		}
	}
	h := hist[bg]
	bm := 0
	for m := range h {
		if h[m] > h[bm] {
			bm = m
		}
	}
	return bg * bm
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var lines []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			lines = append(lines, l)
		}
	}
	sort.Strings(lines)
	hist := map[int]*[60]int{}
	guard, start := 0, 0
	for _, l := range lines {
		minute, _ := strconv.Atoi(l[15:17])
		switch {
		case strings.Contains(l, "#"):
			f := strings.Fields(strings.Split(l, "#")[1])
			guard, _ = strconv.Atoi(f[0])
			if hist[guard] == nil {
				hist[guard] = new([60]int)
			}
		case strings.Contains(l, "falls"):
			start = minute
		default:
			for m := start; m < minute; m++ {
				hist[guard][m]++
			}
		}
	}
	fmt.Println(best(hist, func(h *[60]int) int {
		s := 0
		for _, v := range h {
			s += v
		}
		return s
	}))
	fmt.Println(best(hist, func(h *[60]int) int {
		m := 0
		for _, v := range h {
			if v > m {
				m = v
			}
		}
		return m
	}))
}
