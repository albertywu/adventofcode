// Day 3: count squares (axis-aligned; then any rotation) whose four corners are all trees.
// Every square has one edge vector (a, b), a > 0, b >= 0; corners p, p+(a,b), p+(a-b,a+b), p+(-b,a).
package main

import (
	"fmt"
	"os"
	"strings"
)

var tree [][]bool
var H, W int

func at(x, y int) bool { return x >= 0 && x < W && tree[y][x] }

func count(axisOnly bool) int {
	n := 0
	for a := 1; a < H; a++ {
		maxB := H - a
		if axisOnly {
			maxB = 1
		}
		for b := 0; b < maxB; b++ {
			for y := 0; y < H-a-b; y++ {
				for x := 0; x < W; x++ {
					if tree[y][x] && at(x+a, y+b) && at(x+a-b, y+a+b) && at(x-b, y+a) {
						n++
					}
				}
			}
		}
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" {
			continue
		}
		row := make([]bool, len(line))
		for i, ch := range line {
			row[i] = ch == '#'
		}
		tree = append(tree, row)
	}
	H, W = len(tree), len(tree[0])
	fmt.Println(count(true))
	fmt.Println(count(false))
}
