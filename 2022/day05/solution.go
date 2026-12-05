// Parse stacks from the drawing (crate letters at column 1+4i), then apply moves one-by-one (p1) or in bulk (p2).
package main

import (
	"fmt"
	"os"
	"strings"
)

func run(stacks [][]byte, moves []string, bulk bool) string {
	st := make([][]byte, len(stacks))
	for i, s := range stacks {
		st[i] = append([]byte{}, s...)
	}
	for _, m := range moves {
		var k, a, b int
		fmt.Sscanf(m, "move %d from %d to %d", &k, &a, &b)
		a--
		b--
		from := st[a]
		chunk := append([]byte{}, from[len(from)-k:]...)
		st[a] = from[:len(from)-k]
		if !bulk {
			for i, j := 0, len(chunk)-1; i < j; i, j = i+1, j-1 {
				chunk[i], chunk[j] = chunk[j], chunk[i]
			}
		}
		st[b] = append(st[b], chunk...)
	}
	out := ""
	for _, s := range st {
		if len(s) > 0 {
			out += string(s[len(s)-1])
		}
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimRight(string(data), "\n"), "\n\n", 2)
	rows := strings.Split(parts[0], "\n")
	rows = rows[:len(rows)-1]
	n := (len(rows[len(rows)-1]) + 1) / 4
	stacks := make([][]byte, n)
	for r := len(rows) - 1; r >= 0; r-- {
		for i := 0; i < n; i++ {
			if 1+4*i < len(rows[r]) && rows[r][1+4*i] != ' ' {
				stacks[i] = append(stacks[i], rows[r][1+4*i])
			}
		}
	}
	moves := strings.Split(parts[1], "\n")
	fmt.Println(run(stacks, moves, false))
	fmt.Println(run(stacks, moves, true))
}
