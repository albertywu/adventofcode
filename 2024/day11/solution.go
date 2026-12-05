// Count stones per value in a map; each blink maps counts to new values (order is irrelevant).
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func blink(c map[uint64]uint64) map[uint64]uint64 {
	n := map[uint64]uint64{}
	for v, k := range c {
		s := strconv.FormatUint(v, 10)
		if v == 0 {
			n[1] += k
		} else if len(s)%2 == 0 {
			h := len(s) / 2
			a, _ := strconv.ParseUint(s[:h], 10, 64)
			b, _ := strconv.ParseUint(s[h:], 10, 64)
			n[a] += k
			n[b] += k
		} else {
			n[v*2024] += k
		}
	}
	return n
}

func total(c map[uint64]uint64) uint64 {
	var t uint64
	for _, k := range c {
		t += k
	}
	return t
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	c := map[uint64]uint64{}
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.ParseUint(f, 10, 64)
		c[v]++
	}
	for i := 0; i < 25; i++ {
		c = blink(c)
	}
	fmt.Println(total(c))
	for i := 0; i < 50; i++ {
		c = blink(c)
	}
	fmt.Println(total(c))
}
