// The four trap rules reduce to: new tile is a trap iff left != right. Count safe tiles over N rows.
package main

import (
	"fmt"
	"os"
	"strings"
)

func safeTiles(first string, rows int) int {
	w := len(first)
	row := make([]byte, w)
	next := make([]byte, w)
	for i := range row {
		if first[i] == '^' {
			row[i] = 1
		}
	}
	safe := 0
	for r := 0; r < rows; r++ {
		for i := 0; i < w; i++ {
			safe += int(1 - row[i])
			var l, rt byte
			if i > 0 {
				l = row[i-1]
			}
			if i < w-1 {
				rt = row[i+1]
			}
			next[i] = l ^ rt
		}
		row, next = next, row
	}
	return safe
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	first := strings.TrimSpace(string(b))
	fmt.Println(safeTiles(first, 40))
	fmt.Println(safeTiles(first, 400000))
}
