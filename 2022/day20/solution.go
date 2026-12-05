// Day 20: mix a circular list by moving each original element by its value (mod n-1) in original order.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var nums []int64

func find(a []int, x int) int {
	for i, v := range a {
		if v == x {
			return i
		}
	}
	return -1
}

func grove(key int64, rounds int) int64 {
	n := len(nums)
	vals := make([]int64, n)
	order := make([]int, n)
	for i, v := range nums {
		vals[i] = v * key
		order[i] = i
	}
	m := int64(n - 1)
	for r := 0; r < rounds; r++ {
		for i := 0; i < n; i++ {
			p := find(order, i)
			order = append(order[:p], order[p+1:]...)
			np := int(((int64(p)+vals[i])%m + m) % m)
			order = append(order, 0)
			copy(order[np+1:], order[np:])
			order[np] = i
		}
	}
	zero := 0
	for i, v := range nums {
		if v == 0 {
			zero = i
		}
	}
	z := find(order, zero)
	var sum int64
	for _, k := range []int{1000, 2000, 3000} {
		sum += vals[order[(z+k)%n]]
	}
	return sum
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) != "" {
			v, _ := strconv.ParseInt(strings.TrimSpace(l), 10, 64)
			nums = append(nums, v)
		}
	}
	fmt.Println(grove(1, 1))
	fmt.Println(grove(811589153, 10))
}
