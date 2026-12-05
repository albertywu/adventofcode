// Brute-force the range: digits non-decreasing; part 1 needs a run >= 2, part 2 a run of exactly 2.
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
	parts := strings.Split(strings.TrimSpace(string(data)), "-")
	lo, _ := strconv.Atoi(parts[0])
	hi, _ := strconv.Atoi(parts[1])
	p1, p2 := 0, 0
	for n := lo; n <= hi; n++ {
		s := strconv.Itoa(n)
		ok, big, two := true, false, false
		for i := 0; i < len(s); {
			j := i
			for j < len(s) && s[j] == s[i] {
				j++
			}
			if i > 0 && s[i] < s[i-1] {
				ok = false
			}
			if j-i >= 2 {
				big = true
			}
			if j-i == 2 {
				two = true
			}
			i = j
		}
		if !ok {
			continue
		}
		if big {
			p1++
		}
		if two {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
