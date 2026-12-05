// Memory game: slice of last-spoken turn per number; run to turn 2020 and 30000000.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var nums []int

func play(n int) int {
	last := make([]int32, n)
	for i := 0; i < len(nums)-1; i++ {
		last[nums[i]] = int32(i + 1)
	}
	cur := nums[len(nums)-1]
	for t := len(nums); t < n; t++ {
		nxt := 0
		if last[cur] != 0 {
			nxt = t - int(last[cur])
		}
		last[cur] = int32(t)
		cur = nxt
	}
	return cur
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, f := range strings.Split(strings.TrimSpace(string(data)), ",") {
		v, _ := strconv.Atoi(f)
		nums = append(nums, v)
	}
	fmt.Println(play(2020))
	fmt.Println(play(30000000))
}
