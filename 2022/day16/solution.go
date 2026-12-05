// Day 16: Floyd-Warshall distances, then DFS over useful valves recording the best pressure per opened-set bitmask;
// part 2 is the best sum over two disjoint masks (me and the elephant).
package main

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

var (
	d      [][]int
	flow   []int
	useful []int
	best   []int
)

func dfs(pos, left, mask, pressure int) {
	if best[mask] < pressure {
		best[mask] = pressure
	}
	for bi, v := range useful {
		t := left - d[pos][v] - 1
		if mask&(1<<bi) == 0 && t > 0 {
			dfs(v, t, mask|1<<bi, pressure+t*flow[v])
		}
	}
}

func bestPerMask(minutes, start int) []int {
	best = make([]int, 1<<len(useful))
	for i := range best {
		best[i] = -1
	}
	dfs(start, minutes, 0, 0)
	return best
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`Valve (\w+) has flow rate=(\d+); tunnels? leads? to valves? (.*)`)
	var names []string
	var adj [][]string
	for _, l := range strings.Split(string(data), "\n") {
		m := re.FindStringSubmatch(l)
		if m == nil {
			continue
		}
		names = append(names, m[1])
		f, _ := strconv.Atoi(m[2])
		flow = append(flow, f)
		adj = append(adj, strings.Split(strings.TrimSpace(m[3]), ", "))
	}
	idx := map[string]int{}
	for i, nm := range names {
		idx[nm] = i
	}
	n := len(names)
	const INF = 1000000000
	d = make([][]int, n)
	for i := range d {
		d[i] = make([]int, n)
		for j := range d[i] {
			if i != j {
				d[i][j] = INF
			}
		}
		for _, x := range adj[i] {
			d[i][idx[x]] = 1
		}
	}
	for k := 0; k < n; k++ {
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				d[i][j] = min(d[i][j], d[i][k]+d[k][j])
			}
		}
	}
	for i := 0; i < n; i++ {
		if flow[i] > 0 {
			useful = append(useful, i)
		}
	}
	start := idx["AA"]
	best1 := bestPerMask(30, start)
	p1 := 0
	for _, p := range best1 {
		p1 = max(p1, p)
	}
	fmt.Println(p1)
	type mp struct{ m, p int }
	var b []mp
	for m, p := range bestPerMask(26, start) {
		if p >= 0 {
			b = append(b, mp{m, p})
		}
	}
	sort.Slice(b, func(i, j int) bool { return b[i].p > b[j].p })
	ans := 0
	for i := range b {
		if b[i].p*2 < ans {
			break
		}
		for j := i + 1; j < len(b); j++ {
			if b[i].p+b[j].p <= ans {
				break
			}
			if b[i].m&b[j].m == 0 {
				ans = b[i].p + b[j].p
			}
		}
	}
	fmt.Println(ans)
}
