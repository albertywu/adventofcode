// Sieve: each elf adds presents to its multiples; find first house reaching target.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var t int

func solve(per, limit int) int {
	n := t/per + 1
	h := make([]int, n+1)
	for e := 1; e <= n; e++ {
		end := n
		if limit > 0 && e*limit < n {
			end = e * limit
		}
		for k := e; k <= end; k += e {
			h[k] += e * per
		}
	}
	for i := 1; i <= n; i++ {
		if h[i] >= t {
			return i
		}
	}
	return -1
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	b, _ := os.ReadFile(p)
	t, _ = strconv.Atoi(strings.TrimSpace(string(b)))
	fmt.Println(solve(10, 0))
	fmt.Println(solve(11, 50))
}
