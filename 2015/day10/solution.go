// Day 10: iterate look-and-say 40 and 50 times with a run-length scan.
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
	b, _ := os.ReadFile(path)
	s := []byte(strings.TrimSpace(string(b)))
	lengths := map[int]int{}
	for step := 1; step <= 50; step++ {
		var out []byte
		for i := 0; i < len(s); {
			j := i
			for j < len(s) && s[j] == s[i] {
				j++
			}
			out = strconv.AppendInt(out, int64(j-i), 10)
			out = append(out, s[i])
			i = j
		}
		s = out
		lengths[step] = len(s)
	}
	fmt.Println(lengths[40])
	fmt.Println(lengths[50])
}
