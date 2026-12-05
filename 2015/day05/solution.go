// Day 5: count strings passing two rule sets, checked with plain scans over adjacent characters.
package main

import (
	"fmt"
	"os"
	"strings"
)

func nice1(s string) bool {
	vowels, double := 0, false
	for i := 0; i < len(s); i++ {
		if strings.IndexByte("aeiou", s[i]) >= 0 {
			vowels++
		}
		if i+1 < len(s) && s[i] == s[i+1] {
			double = true
		}
	}
	for _, p := range []string{"ab", "cd", "pq", "xy"} {
		if strings.Contains(s, p) {
			return false
		}
	}
	return vowels >= 3 && double
}

func nice2(s string) bool {
	pair, sandwich := false, false
	for i := 0; i+1 < len(s); i++ {
		if strings.Contains(s[i+2:], s[i:i+2]) {
			pair = true
		}
	}
	for i := 0; i+2 < len(s); i++ {
		if s[i] == s[i+2] {
			sandwich = true
		}
	}
	return pair && sandwich
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	c1, c2 := 0, 0
	for _, s := range strings.Fields(string(b)) {
		if nice1(s) {
			c1++
		}
		if nice2(s) {
			c2++
		}
	}
	fmt.Println(c1)
	fmt.Println(c2)
}
