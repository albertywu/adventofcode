// Paint every claim onto a 1000x1000 grid counting coverage; part 2 is the claim whose cells are all covered once.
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
	var claims [][]int
	for _, l := range strings.Split(string(data), "\n") {
		if l == "" {
			continue
		}
		var c []int
		for _, m := range re.FindAllString(l, -1) {
			n, _ := strconv.Atoi(m)
			c = append(c, n)
		}
		claims = append(claims, c)
	}
	const N = 1000
	grid := make([]int, N*N)
	for _, c := range claims {
		for i := c[2]; i < c[2]+c[4]; i++ {
			for j := c[1]; j < c[1]+c[3]; j++ {
				grid[i*N+j]++
			}
		}
	}
	over := 0
	for _, v := range grid {
		if v > 1 {
			over++
		}
	}
	fmt.Println(over)
	for _, c := range claims {
		ok := true
		for i := c[2]; i < c[2]+c[4] && ok; i++ {
			for j := c[1]; j < c[1]+c[3]; j++ {
				if grid[i*N+j] != 1 {
					ok = false
					break
				}
			}
		}
		if ok {
			fmt.Println(c[0])
			break
		}
	}
}
