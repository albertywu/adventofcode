// Day 2: per game take the max of each colour seen; part 1 checks against 12/13/14, part 2 sums the products.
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
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" {
			continue
		}
		t := strings.Fields(strings.NewReplacer(":", " ", ";", " ", ",", " ").Replace(line))
		mx := map[string]int{}
		for i := 2; i+1 < len(t); i += 2 {
			n, _ := strconv.Atoi(t[i])
			if n > mx[t[i+1]] {
				mx[t[i+1]] = n
			}
		}
		if mx["red"] <= 12 && mx["green"] <= 13 && mx["blue"] <= 14 {
			id, _ := strconv.Atoi(t[1])
			p1 += id
		}
		p2 += mx["red"] * mx["green"] * mx["blue"]
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
