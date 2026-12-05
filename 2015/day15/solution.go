// Cookies: enumerate every split of 100 teaspoons across the ingredients; part 2 requires exactly 500 calories.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

var ings [][5]int
var best1, best2 int

func rec(i, left int, tot [5]int) {
	n := len(ings)
	if i == n-1 {
		score := 1
		for k := 0; k < 5; k++ {
			tot[k] += left * ings[i][k]
		}
		for k := 0; k < 4; k++ {
			score *= max(tot[k], 0)
		}
		best1 = max(best1, score)
		if tot[4] == 500 {
			best2 = max(best2, score)
		}
		return
	}
	for a := 0; a <= left; a++ {
		t := tot
		for k := 0; k < 5; k++ {
			t[k] += a * ings[i][k]
		}
		rec(i+1, left-a, t)
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	for _, line := range strings.Split(string(data), "\n") {
		m := re.FindAllString(line, -1)
		if len(m) < 5 {
			continue
		}
		var r [5]int
		for k := 0; k < 5; k++ {
			r[k], _ = strconv.Atoi(m[k])
		}
		ings = append(ings, r)
	}
	rec(0, 100, [5]int{})
	fmt.Println(best1)
	fmt.Println(best2)
}
