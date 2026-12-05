// Parent map; part 1 sums depths, part 2 is the tree distance between YOU's and SAN's parents.
package main

import (
	"fmt"
	"os"
	"strings"
)

var parent = map[string]string{}

func ancestors(x string) []string {
	var out []string
	for {
		p, ok := parent[x]
		if !ok {
			return out
		}
		out = append(out, p)
		x = p
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, line := range strings.Fields(string(data)) {
		a, b, _ := strings.Cut(line, ")")
		parent[b] = a
	}
	total := 0
	for x := range parent {
		total += len(ancestors(x))
	}
	fmt.Println(total)
	you := map[string]int{}
	for i, a := range ancestors("YOU") {
		you[a] = i
	}
	for j, a := range ancestors("SAN") {
		if i, ok := you[a]; ok {
			fmt.Println(i + j)
			break
		}
	}
}
