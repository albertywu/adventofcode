// DFS over all bridges; part 1 = max strength, part 2 = max (length, strength).
package main

import (
	"bufio"
	"fmt"
	"os"
)

var (
	comps                   [][2]int
	used                    []bool
	best1, bestLen, bestStr int
)

func dfs(port, strength, length int) {
	if strength > best1 {
		best1 = strength
	}
	if length > bestLen || (length == bestLen && strength > bestStr) {
		bestLen, bestStr = length, strength
	}
	for i, c := range comps {
		if !used[i] && (c[0] == port || c[1] == port) {
			used[i] = true
			next := c[0]
			if c[0] == port {
				next = c[1]
			}
			dfs(next, strength+c[0]+c[1], length+1)
			used[i] = false
		}
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	f, err := os.Open(path)
	if err != nil {
		panic(err)
	}
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		var a, b int
		if n, _ := fmt.Sscanf(sc.Text(), "%d/%d", &a, &b); n == 2 {
			comps = append(comps, [2]int{a, b})
		}
	}
	used = make([]bool, len(comps))
	dfs(0, 0, 0)
	fmt.Println(best1)
	fmt.Println(bestStr)
}
