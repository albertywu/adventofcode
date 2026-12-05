// Greedy: pick the largest possible subsequence of k digits (2 for part 1, 12 for part 2) per bank.
package main

import (
	"fmt"
	"os"
	"strings"
)

func best(line string, k int) int64 {
	var out int64
	start := 0
	for i := 0; i < k; i++ {
		end := len(line) - (k - i - 1)
		bi := start
		for j := start; j < end; j++ {
			if line[j] > line[bi] {
				bi = j
			}
		}
		out = out*10 + int64(line[bi]-'0')
		start = bi + 1
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Fields(string(data))
	for _, k := range []int{2, 12} {
		var sum int64
		for _, l := range lines {
			sum += best(l, k)
		}
		fmt.Println(sum)
	}
}
