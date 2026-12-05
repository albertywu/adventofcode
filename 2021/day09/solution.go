// Part 1: low points are cells lower than all 4 neighbours (risk = height+1). Part 2: flood-fill basins (regions
// separated by 9s) and multiply the three largest sizes.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

var dirs = [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g := strings.Fields(string(data))
	H, W := len(g), len(g[0])
	in := func(r, c int) bool { return r >= 0 && r < H && c >= 0 && c < W }

	p1 := 0
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			low := true
			for _, d := range dirs {
				if a, b := r+d[0], c+d[1]; in(a, b) && g[a][b] <= g[r][c] {
					low = false
				}
			}
			if low {
				p1 += int(g[r][c]-'0') + 1
			}
		}
	}
	fmt.Println(p1)

	seen := make([][]bool, H)
	for i := range seen {
		seen[i] = make([]bool, W)
	}
	var sizes []int
	for r := 0; r < H; r++ {
		for c := 0; c < W; c++ {
			if g[r][c] == '9' || seen[r][c] {
				continue
			}
			seen[r][c] = true
			stack := [][2]int{{r, c}}
			n := 0
			for len(stack) > 0 {
				cur := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				n++
				for _, d := range dirs {
					a, b := cur[0]+d[0], cur[1]+d[1]
					if in(a, b) && g[a][b] != '9' && !seen[a][b] {
						seen[a][b] = true
						stack = append(stack, [2]int{a, b})
					}
				}
			}
			sizes = append(sizes, n)
		}
	}
	sort.Sort(sort.Reverse(sort.IntSlice(sizes)))
	fmt.Println(sizes[0] * sizes[1] * sizes[2])
}
