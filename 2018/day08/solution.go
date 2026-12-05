// Recursive parse of the tree: returns (metadata sum, node value) for each node.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var nums []int
var pos int

func parse() (int, int) {
	nc, nm := nums[pos], nums[pos+1]
	pos += 2
	kids := make([]int, nc)
	total := 0
	for k := 0; k < nc; k++ {
		s, v := parse()
		total += s
		kids[k] = v
	}
	msum, value := 0, 0
	for k := 0; k < nm; k++ {
		m := nums[pos]
		pos++
		msum += m
		if m >= 1 && m <= nc {
			value += kids[m-1]
		}
	}
	total += msum
	if nc == 0 {
		value = msum
	}
	return total, value
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f)
		nums = append(nums, n)
	}
	t, v := parse()
	fmt.Println(t)
	fmt.Println(v)
}
