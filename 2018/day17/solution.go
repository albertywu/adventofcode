// Iterative water flow: a stack of falling streams; each stream falls until it lands, then
// spreads sideways, rising a row at a time while bounded by walls on both sides (settled ~).
// An unbounded row becomes flowing water (|) and spawns new streams at its open edges.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func solid(c byte) bool { return c == '#' || c == '~' }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	var cx, cy []int
	for _, l := range strings.Split(string(data), "\n") {
		if l == "" {
			continue
		}
		m := re.FindAllString(l, -1)
		a, _ := strconv.Atoi(m[0])
		b0, _ := strconv.Atoi(m[1])
		b1, _ := strconv.Atoi(m[2])
		for b := b0; b <= b1; b++ {
			if l[0] == 'x' {
				cx, cy = append(cx, a), append(cy, b)
			} else {
				cx, cy = append(cx, b), append(cy, a)
			}
		}
	}
	minY, maxY, minX, maxX := cy[0], cy[0], cx[0], cx[0]
	for i := range cx {
		minY, maxY = min(minY, cy[i]), max(maxY, cy[i])
		minX, maxX = min(minX, cx[i]), max(maxX, cx[i])
	}
	minX -= 2
	maxX += 2
	w := maxX - minX + 1
	g := make([][]byte, maxY+2)
	for i := range g {
		g[i] = []byte(strings.Repeat(".", w))
	}
	for i := range cx {
		g[cy[i]][cx[i]-minX] = '#'
	}
	stack := [][2]int{{500 - minX, 0}}
	for len(stack) > 0 {
		s := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		x, y := s[0], s[1]
		for y < maxY && g[y+1][x] == '.' {
			y++
			g[y][x] = '|'
		}
		if y >= maxY || g[y+1][x] == '|' {
			continue
		}
		for {
			lo := x
			for solid(g[y+1][lo]) && g[y][lo-1] != '#' {
				lo--
			}
			hi := x
			for solid(g[y+1][hi]) && g[y][hi+1] != '#' {
				hi++
			}
			leftWall := g[y][lo-1] == '#' && solid(g[y+1][lo])
			rightWall := g[y][hi+1] == '#' && solid(g[y+1][hi])
			if leftWall && rightWall {
				for i := lo; i <= hi; i++ {
					g[y][i] = '~'
				}
				y--
				g[y][x] = '|'
				continue
			}
			for i := lo; i <= hi; i++ {
				g[y][i] = '|'
			}
			if !leftWall && g[y+1][lo] == '.' {
				stack = append(stack, [2]int{lo, y})
			}
			if !rightWall && g[y+1][hi] == '.' {
				stack = append(stack, [2]int{hi, y})
			}
			break
		}
	}
	flow, still := 0, 0
	for y := minY; y <= maxY; y++ {
		for _, ch := range g[y] {
			if ch == '~' {
				still++
			}
			if ch == '~' || ch == '|' {
				flow++
			}
		}
	}
	fmt.Println(flow)
	fmt.Println(still)
}
