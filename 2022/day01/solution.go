// Sum calories per elf (blank-line separated groups); part 1 max, part 2 top-3 sum.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var totals []int
	for _, g := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		s := 0
		for _, f := range strings.Fields(g) {
			n, _ := strconv.Atoi(f)
			s += n
		}
		totals = append(totals, s)
	}
	sort.Sort(sort.Reverse(sort.IntSlice(totals)))
	fmt.Println(totals[0])
	fmt.Println(totals[0] + totals[1] + totals[2])
}
