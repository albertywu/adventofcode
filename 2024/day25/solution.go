// Count lock/key pairs whose column heights sum to at most 5 in every column. Part 2 is the free star.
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
	var locks, keys [][]int
	for _, block := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		rows := strings.Split(block, "\n")
		h := make([]int, len(rows[0]))
		for c := range h {
			h[c] = -1
			for _, r := range rows {
				if r[c] == '#' {
					h[c]++
				}
			}
		}
		if rows[0][0] == '#' {
			locks = append(locks, h)
		} else {
			keys = append(keys, h)
		}
	}
	n := 0
	for _, l := range locks {
		for _, k := range keys {
			ok := true
			for i := range l {
				if l[i]+k[i] > 5 {
					ok = false
					break
				}
			}
			if ok {
				n++
			}
		}
	}
	fmt.Println(n)
	fmt.Println("*")
}
