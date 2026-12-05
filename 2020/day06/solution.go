// Day 6: per blank-line group, part 1 sums size of union of answers, part 2 size of intersection.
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
	for _, g := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		var cnt [26]int
		people := strings.Fields(g)
		for _, p := range people {
			for _, c := range p {
				cnt[c-'a']++
			}
		}
		for _, n := range cnt {
			if n > 0 {
				p1++
			}
			if n == len(people) {
				p2++
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
