// Day 11: increment the password like a base-26 counter until it meets the three rules; part 2 = next after that.
package main

import (
	"fmt"
	"os"
	"strings"
)

func increment(p []byte) {
	for i := len(p) - 1; i >= 0; i-- {
		if p[i] == 'z' {
			p[i] = 'a'
		} else {
			p[i]++
			return
		}
	}
}

func valid(p []byte) bool {
	if strings.ContainsAny(string(p), "iol") {
		return false
	}
	straight := false
	for i := 0; i+2 < len(p); i++ {
		if p[i]+1 == p[i+1] && p[i]+2 == p[i+2] {
			straight = true
		}
	}
	if !straight {
		return false
	}
	pairs := map[byte]bool{}
	for i := 0; i+1 < len(p); i++ {
		if p[i] == p[i+1] {
			pairs[p[i]] = true
		}
	}
	return len(pairs) >= 2
}

func nextPassword(p []byte) []byte {
	q := append([]byte(nil), p...)
	for {
		increment(q)
		if valid(q) {
			return q
		}
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	p1 := nextPassword([]byte(strings.TrimSpace(string(b))))
	fmt.Println(string(p1))
	fmt.Println(string(nextPassword(p1)))
}
