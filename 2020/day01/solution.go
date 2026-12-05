// Day 1: find 2 / 3 entries summing to 2020 and multiply them (set lookup).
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
	var nums []int
	s := map[int]bool{}
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f)
		nums = append(nums, n)
		s[n] = true
	}
	p1, p2 := 0, 0
	for _, a := range nums {
		if p1 == 0 && s[2020-a] {
			p1 = a * (2020 - a)
		}
		for _, b := range nums {
			if p2 == 0 && s[2020-a-b] {
				p2 = a * b * (2020 - a - b)
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
