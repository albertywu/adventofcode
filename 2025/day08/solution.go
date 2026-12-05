// Sort all pairs by distance, union-find: p1 = product of 3 largest circles after K links (K=10 for the 20-box example, else 1000);
// p2 = product of X coords of the pair whose link merges everything into one circuit.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type pair struct {
	d    int64
	i, j int
}

var parent []int

func find(x int) int {
	for parent[x] != x {
		parent[x] = parent[parent[x]]
		x = parent[x]
	}
	return x
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var pts [][3]int64
	for _, l := range strings.Fields(string(data)) {
		f := strings.Split(l, ",")
		var p [3]int64
		for k := 0; k < 3; k++ {
			p[k], _ = strconv.ParseInt(f[k], 10, 64)
		}
		pts = append(pts, p)
	}
	n := len(pts)
	K := 1000
	if n == 20 {
		K = 10
	}
	var pairs []pair
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			var d int64
			for k := 0; k < 3; k++ {
				e := pts[i][k] - pts[j][k]
				d += e * e
			}
			pairs = append(pairs, pair{d, i, j})
		}
	}
	sort.Slice(pairs, func(a, b int) bool { return pairs[a].d < pairs[b].d })
	parent = make([]int, n)
	size := make([]int, n)
	for i := range parent {
		parent[i] = i
		size[i] = 1
	}
	comps := n
	var p1, p2 int64
	got1, got2 := false, false
	for idx, p := range pairs {
		a, b := find(p.i), find(p.j)
		if a != b {
			if size[a] < size[b] {
				a, b = b, a
			}
			parent[b] = a
			size[a] += size[b]
			comps--
			if comps == 1 {
				p2 = pts[p.i][0] * pts[p.j][0]
				got2 = true
			}
		}
		if idx+1 == K {
			var top []int
			for r := 0; r < n; r++ {
				if find(r) == r {
					top = append(top, size[r])
				}
			}
			sort.Sort(sort.Reverse(sort.IntSlice(top)))
			p1 = int64(top[0] * top[1] * top[2])
			got1 = true
		}
		if got1 && got2 {
			break
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
