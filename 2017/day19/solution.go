// Walk the path: go straight, at '+' turn to the perpendicular side that has track; collect letters and count steps.
package main

import (
	"fmt"
	"os"
	"strings"
)

var grid []string

func at(r, c int) byte {
	if r >= 0 && r < len(grid) && c >= 0 && c < len(grid[r]) {
		return grid[r][c]
	}
	return ' '
}

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	grid = strings.Split(string(data), "\n")
	for len(grid) > 0 && strings.TrimSpace(grid[len(grid)-1]) == "" {
		grid = grid[:len(grid)-1]
	}
	r, c := 0, strings.IndexByte(grid[0], '|')
	dr, dc := 1, 0
	letters, steps := "", 0
	for at(r, c) != ' ' {
		ch := at(r, c)
		if (ch >= 'A' && ch <= 'Z') || (ch >= 'a' && ch <= 'z') {
			letters += string(ch)
		} else if ch == '+' {
			for _, d := range [][2]int{{dc, dr}, {-dc, -dr}} {
				if at(r+d[0], c+d[1]) != ' ' {
					dr, dc = d[0], d[1]
					break
				}
			}
		}
		steps++
		r, c = r+dr, c+dc
	}
	fmt.Println(letters)
	fmt.Println(steps)
}
