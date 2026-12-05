// Try every target position; cost is |d| (part 1) or d(d+1)/2 (part 2). Brute force is fast enough.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var xs []int
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		n, _ := strconv.Atoi(s)
		xs = append(xs, n)
	}
	lo, hi := xs[0], xs[0]
	for _, x := range xs {
		lo, hi = min(lo, x), max(hi, x)
	}
	best1, best2 := 1<<62, 1<<62
	for p := lo; p <= hi; p++ {
		c1, c2 := 0, 0
		for _, x := range xs {
			d := x - p
			if d < 0 {
				d = -d
			}
			c1 += d
			c2 += d * (d + 1) / 2
		}
		best1, best2 = min(best1, c1), min(best2, c2)
	}
	fmt.Println(best1)
	fmt.Println(best2)
}
