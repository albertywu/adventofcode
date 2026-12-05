// Count increases between values, and between sliding windows of 3 (compare a[i] vs a[i-3]).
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
	var a []int
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f)
		a = append(a, n)
	}
	count := func(k int) int {
		c := 0
		for i := k; i < len(a); i++ {
			if a[i] > a[i-k] {
				c++
			}
		}
		return c
	}
	fmt.Println(count(1))
	fmt.Println(count(3))
}
