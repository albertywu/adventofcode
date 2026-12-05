// Union-find over points with Manhattan distance <= 3; answer is the number of components. Part 2: free star.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var parent []int

func find(a int) int {
	for parent[a] != a {
		parent[a] = parent[parent[a]]
		a = parent[a]
	}
	return a
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var pts [][4]int
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		var p [4]int
		for i, s := range strings.Split(strings.TrimSpace(l), ",") {
			p[i], _ = strconv.Atoi(s)
		}
		pts = append(pts, p)
	}
	parent = make([]int, len(pts))
	for i := range parent {
		parent[i] = i
	}
	for i := range pts {
		for j := 0; j < i; j++ {
			d := 0
			for k := 0; k < 4; k++ {
				d += abs(pts[i][k] - pts[j][k])
			}
			if d <= 3 {
				parent[find(i)] = find(j)
			}
		}
	}
	n := 0
	for i := range pts {
		if find(i) == i {
			n++
		}
	}
	fmt.Println(n)
	fmt.Println("*")
}
