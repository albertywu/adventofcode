// Day 3: scan numbers; a number is a part if any neighbour is a symbol. '*' touching exactly two numbers is a gear.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func isDigit(b byte) bool { return b >= '0' && b <= '9' }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	g := strings.Fields(string(data))
	H, W := len(g), len(g[0])
	p1 := 0
	gears := map[int][]int{}
	for r := 0; r < H; r++ {
		c := 0
		for c < W {
			if !isDigit(g[r][c]) {
				c++
				continue
			}
			e := c
			for e < W && isDigit(g[r][e]) {
				e++
			}
			n, _ := strconv.Atoi(g[r][c:e])
			part := false
			for rr := max(0, r-1); rr < min(H, r+2); rr++ {
				for cc := max(0, c-1); cc < min(W, e+1); cc++ {
					ch := g[rr][cc]
					if !isDigit(ch) && ch != '.' {
						part = true
						if ch == '*' {
							gears[rr*W+cc] = append(gears[rr*W+cc], n)
						}
					}
				}
			}
			if part {
				p1 += n
			}
			c = e
		}
	}
	p2 := 0
	for _, v := range gears {
		if len(v) == 2 {
			p2 += v[0] * v[1]
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
