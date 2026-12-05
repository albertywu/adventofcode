// Parse ranges + IDs; p1 counts IDs inside any range; p2 sums the size of the merged range union.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	var ranges [][2]int64
	for _, l := range strings.Fields(parts[0]) {
		ab := strings.Split(l, "-")
		a, _ := strconv.ParseInt(ab[0], 10, 64)
		b, _ := strconv.ParseInt(ab[1], 10, 64)
		ranges = append(ranges, [2]int64{a, b})
	}
	sort.Slice(ranges, func(i, j int) bool { return ranges[i][0] < ranges[j][0] })
	p1 := 0
	for _, s := range strings.Fields(parts[1]) {
		id, _ := strconv.ParseInt(s, 10, 64)
		for _, r := range ranges {
			if r[0] <= id && id <= r[1] {
				p1++
				break
			}
		}
	}
	fmt.Println(p1)
	var total int64
	hi := int64(-1)
	for _, r := range ranges {
		a, b := r[0], r[1]
		if a < hi+1 {
			a = hi + 1
		}
		if b >= a {
			total += b - a + 1
			hi = b
		}
	}
	fmt.Println(total)
}
