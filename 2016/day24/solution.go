// BFS from each numbered location for pairwise distances, then bitmask DP (TSP) for path and return-trip.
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
	grid := strings.Fields(string(data))
	H, W := len(grid), len(grid[0])
	pts := map[int][2]int{}
	for y, r := range grid {
		for x := 0; x < W; x++ {
			if r[x] >= '0' && r[x] <= '9' {
				pts[int(r[x]-'0')] = [2]int{x, y}
			}
		}
	}
	n := len(pts)
	d := make([][]int, n)
	for i := 0; i < n; i++ {
		dist := make([]int, W*H)
		for k := range dist {
			dist[k] = -1
		}
		s := pts[i]
		dist[s[1]*W+s[0]] = 0
		q := [][2]int{s}
		for h := 0; h < len(q); h++ {
			x, y := q[h][0], q[h][1]
			for _, dd := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				nx, ny := x+dd[0], y+dd[1]
				if grid[ny][nx] != '#' && dist[ny*W+nx] < 0 {
					dist[ny*W+nx] = dist[y*W+x] + 1
					q = append(q, [2]int{nx, ny})
				}
			}
		}
		d[i] = make([]int, n)
		for j := 0; j < n; j++ {
			p := pts[j]
			d[i][j] = dist[p[1]*W+p[0]]
		}
	}
	const inf = 1 << 60
	full := 1<<n - 1
	dp := make([][]int, full+1)
	for m := range dp {
		dp[m] = make([]int, n)
		for i := range dp[m] {
			dp[m][i] = inf
		}
	}
	dp[1][0] = 0
	for mask := 0; mask <= full; mask++ {
		for last := 0; last < n; last++ {
			cur := dp[mask][last]
			if cur == inf {
				continue
			}
			for nxt := 0; nxt < n; nxt++ {
				if mask>>nxt&1 == 0 {
					m2 := mask | 1<<nxt
					if v := cur + d[last][nxt]; v < dp[m2][nxt] {
						dp[m2][nxt] = v
					}
				}
			}
		}
	}
	p1, p2 := inf, inf
	for i := 0; i < n; i++ {
		p1 = min(p1, dp[full][i])
		p2 = min(p2, dp[full][i]+d[i][0])
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
