// Crab Cups as a successor array (linked list by label); part 2 uses 1M cups and 10M moves.
package main

import (
	"fmt"
	"os"
	"strings"
)

var digits []int

func play(n, moves int) []int32 {
	order := append([]int(nil), digits...)
	for i := len(digits) + 1; i <= n; i++ {
		order = append(order, i)
	}
	nxt := make([]int32, n+1)
	for i := 0; i < n; i++ {
		nxt[order[i]] = int32(order[(i+1)%n])
	}
	cur := int32(order[0])
	for m := 0; m < moves; m++ {
		a := nxt[cur]
		b := nxt[a]
		c := nxt[b]
		nxt[cur] = nxt[c]
		d := cur - 1
		if d == 0 {
			d = int32(n)
		}
		for d == a || d == b || d == c {
			d--
			if d == 0 {
				d = int32(n)
			}
		}
		nxt[c] = nxt[d]
		nxt[d] = a
		cur = nxt[cur]
	}
	return nxt
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, c := range strings.TrimSpace(string(data)) {
		digits = append(digits, int(c-'0'))
	}
	nxt := play(len(digits), 100)
	s := ""
	for x := nxt[1]; x != 1; x = nxt[x] {
		s += fmt.Sprint(x)
	}
	fmt.Println(s)
	nxt = play(1000000, 10000000)
	fmt.Println(int64(nxt[1]) * int64(nxt[nxt[1]]))
}
