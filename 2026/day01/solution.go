// Day 1: product of the three most / least common IDs.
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
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	counts := map[int]int{}
	for _, f := range strings.Fields(string(data)) {
		n, _ := strconv.Atoi(f)
		counts[n]++
	}
	ids := make([]int, 0, len(counts))
	for id := range counts {
		ids = append(ids, id)
	}
	sort.SliceStable(ids, func(i, j int) bool { return counts[ids[i]] < counts[ids[j]] })
	n := len(ids)
	fmt.Println(ids[n-1] * ids[n-2] * ids[n-3])
	fmt.Println(ids[0] * ids[1] * ids[2])
}
