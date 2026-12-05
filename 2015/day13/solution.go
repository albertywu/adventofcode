// Seating: brute-force all circular permutations (first person fixed); part 2 adds a neutral "me".
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func best(n int, val [][]int) int {
	used := make([]bool, n)
	used[0] = true
	top := -1 << 60
	var rec func(last, count, sum int)
	rec = func(last, count, sum int) {
		if count == n {
			if s := sum + val[last][0]; s > top {
				top = s
			}
			return
		}
		for i := 1; i < n; i++ {
			if used[i] {
				continue
			}
			used[i] = true
			rec(i, count+1, sum+val[last][i])
			used[i] = false
		}
	}
	rec(0, 1, 0)
	return top
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`(\w+) would (gain|lose) (\d+) happiness units by sitting next to (\w+)\.`)
	idx := map[string]int{}
	id := func(s string) int {
		if v, ok := idx[s]; ok {
			return v
		}
		idx[s] = len(idx)
		return idx[s]
	}
	type edge struct{ a, b, v int }
	var edges []edge
	for _, line := range strings.Split(string(data), "\n") {
		m := re.FindStringSubmatch(line)
		if m == nil {
			continue
		}
		v, _ := strconv.Atoi(m[3])
		if m[2] == "lose" {
			v = -v
		}
		edges = append(edges, edge{id(m[1]), id(m[4]), v})
	}
	n := len(idx)
	for _, k := range []int{n, n + 1} {
		val := make([][]int, k)
		for i := range val {
			val[i] = make([]int, k)
		}
		for _, e := range edges {
			val[e.a][e.b] += e.v
			val[e.b][e.a] += e.v
		}
		fmt.Println(best(k, val))
	}
}
