// Part 1: BFS after the first 1024 bytes fall. Part 2: binary search for the first byte that cuts off the exit.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var bytesList [][2]int
var N int

func steps(k int) int {
	blocked := make([]bool, N*N)
	for _, b := range bytesList[:k] {
		blocked[b[1]*N+b[0]] = true
	}
	seen := make([]bool, N*N)
	seen[0] = true
	frontier := [][2]int{{0, 0}}
	for d := 0; len(frontier) > 0; d++ {
		var next [][2]int
		for _, p := range frontier {
			x, y := p[0], p[1]
			if x == N-1 && y == N-1 {
				return d
			}
			for _, q := range [][2]int{{x + 1, y}, {x - 1, y}, {x, y + 1}, {x, y - 1}} {
				if q[0] >= 0 && q[0] < N && q[1] >= 0 && q[1] < N && !blocked[q[1]*N+q[0]] && !seen[q[1]*N+q[0]] {
					seen[q[1]*N+q[0]] = true
					next = append(next, q)
				}
			}
		}
		frontier = next
	}
	return -1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		p := strings.Split(l, ",")
		x, _ := strconv.Atoi(p[0])
		y, _ := strconv.Atoi(p[1])
		bytesList = append(bytesList, [2]int{x, y})
	}
	K := 1024
	N = 71
	if len(bytesList) < 100 {
		N, K = 7, 12
	}
	fmt.Println(steps(K))
	lo, hi := 0, len(bytesList) // steps(lo) reachable, steps(hi) unreachable
	for hi-lo > 1 {
		mid := (lo + hi) / 2
		if steps(mid) < 0 {
			hi = mid
		} else {
			lo = mid
		}
	}
	fmt.Printf("%d,%d\n", bytesList[hi-1][0], bytesList[hi-1][1])
}
