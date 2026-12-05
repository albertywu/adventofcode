// Day 1: first/last digit per line; part 2 also accepts spelled-out digits (overlaps allowed).
package main

import (
	"fmt"
	"os"
	"strings"
)

var words = []string{"one", "two", "three", "four", "five", "six", "seven", "eight", "nine"}

func val(line string, useWords bool) int {
	var ds []int
	for i := 0; i < len(line); i++ {
		if line[i] >= '0' && line[i] <= '9' {
			ds = append(ds, int(line[i]-'0'))
		} else if useWords {
			for k, w := range words {
				if strings.HasPrefix(line[i:], w) {
					ds = append(ds, k+1)
				}
			}
		}
	}
	if len(ds) == 0 {
		return 0
	}
	return ds[0]*10 + ds[len(ds)-1]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	a, b := 0, 0
	for _, l := range strings.Fields(string(data)) {
		a += val(l, false)
		b += val(l, true)
	}
	fmt.Println(a)
	fmt.Println(b)
}
