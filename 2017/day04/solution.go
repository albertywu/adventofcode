// Part 1: lines with no repeated word. Part 2: no two words that are anagrams (compare sorted letters).
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func ok(words []string) bool {
	seen := map[string]bool{}
	for _, w := range words {
		if seen[w] {
			return false
		}
		seen[w] = true
	}
	return true
}

func sorted(s string) string {
	b := []byte(s)
	sort.Slice(b, func(i, j int) bool { return b[i] < b[j] })
	return string(b)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		words := strings.Fields(line)
		if len(words) == 0 {
			continue
		}
		if ok(words) {
			p1++
		}
		var s []string
		for _, w := range words {
			s = append(s, sorted(w))
		}
		if ok(s) {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
