// Per column, the most common letter (part 1) and least common letter (part 2).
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
	lines := strings.Fields(string(data))
	p1, p2 := "", ""
	for c := 0; c < len(lines[0]); c++ {
		var cnt [256]int
		for _, l := range lines {
			cnt[l[c]]++
		}
		hi, lo := byte(0), byte(0)
		for ch := 0; ch < 256; ch++ {
			if cnt[ch] == 0 {
				continue
			}
			if cnt[hi] == 0 || cnt[ch] > cnt[hi] {
				hi = byte(ch)
			}
			if cnt[lo] == 0 || cnt[ch] < cnt[lo] {
				lo = byte(ch)
			}
		}
		p1 += string(hi)
		p2 += string(lo)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
