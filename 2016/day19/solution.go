// Part 1: circular linked list, each elf unlinks its neighbour. Part 2: the victim is "across"; keep a pointer
// to the node before it, which advances one step only when the circle size is odd.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func ring(n int) []int32 {
	nxt := make([]int32, n)
	for i := range nxt {
		nxt[i] = int32((i + 1) % n)
	}
	return nxt
}

func part1(n int) int {
	nxt := ring(n)
	cur := int32(0)
	for nxt[cur] != cur {
		nxt[cur] = nxt[nxt[cur]]
		cur = nxt[cur]
	}
	return int(cur) + 1
}

func part2(n int) int {
	if n == 1 {
		return 1
	}
	nxt := ring(n)
	cur, pre := int32(0), int32(n/2-1)
	for size := n; size > 1; size-- {
		nxt[pre] = nxt[nxt[pre]]
		if size%2 == 1 {
			pre = nxt[pre]
		}
		cur = nxt[cur]
	}
	return int(cur) + 1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	n, _ := strconv.Atoi(strings.TrimSpace(string(b)))
	fmt.Println(part1(n))
	fmt.Println(part2(n))
}
