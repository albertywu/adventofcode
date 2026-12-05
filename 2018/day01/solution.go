// Part 1: sum of changes. Part 2: loop the list, track seen running sums in a map.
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
	sum := 0
	for _, s := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(s)
		nums = append(nums, n)
		sum += n
	}
	fmt.Println(sum)
	seen := map[int]bool{0: true}
	f := 0
	for {
		for _, n := range nums {
			f += n
			if seen[f] {
				fmt.Println(f)
				return
			}
			seen[f] = true
		}
	}
}
