// Part 1: count ids with a letter appearing exactly 2x / 3x. Part 2: find the pair differing in one position.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	ids := strings.Fields(string(data))
	c2, c3 := 0, 0
	for _, s := range ids {
		cnt := map[rune]int{}
		for _, ch := range s {
			cnt[ch]++
		}
		has2, has3 := false, false
		for _, v := range cnt {
			has2 = has2 || v == 2
			has3 = has3 || v == 3
		}
		if has2 {
			c2++
		}
		if has3 {
			c3++
		}
	}
	fmt.Println(c2 * c3)
	for i := range ids {
		for j := i + 1; j < len(ids); j++ {
			a, b := ids[i], ids[j]
			diff, n := -1, 0
			for k := 0; k < len(a) && n < 2; k++ {
				if a[k] != b[k] {
					n++
					diff = k
				}
			}
			if n == 1 {
				fmt.Println(a[:diff] + a[diff+1:])
				return
			}
		}
	}
}
