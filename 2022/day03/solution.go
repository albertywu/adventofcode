// Priority of the item common to both rucksack halves (p1) / to each group of three rucksacks (p2).
package main

import (
	"fmt"
	"os"
	"strings"
)

func prio(c rune) int {
	if c >= 'a' {
		return int(c) - 96
	}
	return int(c) - 38
}

func common(strs ...string) int {
	for _, c := range strs[0] {
		ok := true
		for _, s := range strs[1:] {
			if !strings.ContainsRune(s, c) {
				ok = false
				break
			}
		}
		if ok {
			return prio(c)
		}
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var lines []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			lines = append(lines, l)
		}
	}
	p1, p2 := 0, 0
	for _, l := range lines {
		h := len(l) / 2
		p1 += common(l[:h], l[h:])
	}
	for i := 0; i+2 < len(lines); i += 3 {
		p2 += common(lines[i], lines[i+1], lines[i+2])
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
