// Day 2: parse "lo-hi c: pw"; part 1 counts letter occurrences in range, part 2 XORs two positions.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var lo, hi int
		var c, pw string
		fmt.Sscanf(line, "%d-%d %s %s", &lo, &hi, &c, &pw)
		ch := c[0]
		cnt := strings.Count(pw, string(ch))
		if cnt >= lo && cnt <= hi {
			p1++
		}
		if (pw[lo-1] == ch) != (pw[hi-1] == ch) {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
