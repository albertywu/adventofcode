// Pipes: connected components via DFS. p1 = size of component of program 0, p2 = number of components.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	g := map[int][]int{}
	for _, line := range strings.Split(string(data), "\n") {
		var nums []int
		for _, m := range re.FindAllString(line, -1) {
			v, _ := strconv.Atoi(m)
			nums = append(nums, v)
		}
		if len(nums) > 0 {
			g[nums[0]] = nums[1:]
		}
	}
	seen := map[int]bool{}
	comp := func(s int) int {
		st := []int{s}
		seen[s] = true
		n := 0
		for len(st) > 0 {
			x := st[len(st)-1]
			st = st[:len(st)-1]
			n++
			for _, y := range g[x] {
				if !seen[y] {
					seen[y] = true
					st = append(st, y)
				}
			}
		}
		return n
	}
	fmt.Println(comp(0))
	groups := 1
	for k := range g {
		if !seen[k] {
			comp(k)
			groups++
		}
	}
	fmt.Println(groups)
}
