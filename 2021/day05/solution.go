// Rasterize each segment onto a grid of counters; count cells covered >= 2 times (axis-aligned only, then with diagonals).
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func sign(x int) int {
	if x > 0 {
		return 1
	}
	if x < 0 {
		return -1
	}
	return 0
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	var segs [][4]int
	for _, l := range strings.Split(string(data), "\n") {
		m := re.FindAllString(l, -1)
		if len(m) != 4 {
			continue
		}
		var s [4]int
		for i := range s {
			s[i], _ = strconv.Atoi(m[i])
		}
		segs = append(segs, s)
	}
	overlaps := func(diagonals bool) int {
		g := map[[2]int]int{}
		for _, s := range segs {
			dx, dy := sign(s[2]-s[0]), sign(s[3]-s[1])
			if dx != 0 && dy != 0 && !diagonals {
				continue
			}
			n := max(abs(s[2]-s[0]), abs(s[3]-s[1]))
			for i := 0; i <= n; i++ {
				g[[2]int{s[0] + i*dx, s[1] + i*dy}]++
			}
		}
		c := 0
		for _, v := range g {
			if v >= 2 {
				c++
			}
		}
		return c
	}
	fmt.Println(overlaps(false))
	fmt.Println(overlaps(true))
}
