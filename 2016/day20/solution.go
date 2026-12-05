// Sort and merge blocked ranges; first gap is part 1, total gap size is part 2.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var rs [][2]int64
	for _, l := range strings.Fields(string(data)) {
		var a, b int64
		fmt.Sscanf(l, "%d-%d", &a, &b)
		rs = append(rs, [2]int64{a, b})
	}
	sort.Slice(rs, func(i, j int) bool { return rs[i][0] < rs[j][0] })
	var nxt, allowed, first int64 = 0, 0, -1
	for _, r := range rs {
		if r[0] > nxt {
			if first < 0 {
				first = nxt
			}
			allowed += r[0] - nxt
		}
		if r[1]+1 > nxt {
			nxt = r[1] + 1
		}
	}
	const max = int64(1) << 32
	if nxt < max {
		if first < 0 {
			first = nxt
		}
		allowed += max - nxt
	}
	fmt.Println(first)
	fmt.Println(allowed)
}
