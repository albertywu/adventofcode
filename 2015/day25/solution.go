// Cell (r,c) is the n-th code along diagonals; code = 20151125 * 252533^(n-1) mod 33554393.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	m := regexp.MustCompile(`\d+`).FindAllString(string(data), -1)
	r, _ := strconv.ParseInt(m[0], 10, 64)
	c, _ := strconv.ParseInt(m[1], 10, 64)
	const M = 33554393
	d := r + c - 1
	e := d*(d-1)/2 + c - 1
	b, p := int64(252533), int64(1)
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			p = p * b % M
		}
		b = b * b % M
	}
	fmt.Println(20151125 * p % M)
	fmt.Println("*")
}
