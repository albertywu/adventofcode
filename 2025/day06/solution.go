// Split the worksheet into problems at all-space columns; p1 reads numbers by row, p2 by column.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func apply(op byte, nums []int64) int64 {
	var acc int64 = 1
	if op == '+' {
		acc = 0
	}
	for _, n := range nums {
		if op == '+' {
			acc += n
		} else {
			acc *= n
		}
	}
	return acc
}

func num(s string) int64 {
	v, _ := strconv.ParseInt(strings.TrimSpace(s), 10, 64)
	return v
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	for len(lines) > 0 && strings.TrimSpace(lines[len(lines)-1]) == "" {
		lines = lines[:len(lines)-1]
	}
	W := 0
	for _, l := range lines {
		if len(l) > W {
			W = len(l)
		}
	}
	for i, l := range lines {
		lines[i] = l + strings.Repeat(" ", W-len(l))
	}
	R := len(lines) - 1
	var p1, p2 int64
	start := -1
	for x := 0; x <= W; x++ {
		blank := true
		if x < W {
			for _, l := range lines {
				if l[x] != ' ' {
					blank = false
				}
			}
		}
		if !blank && start < 0 {
			start = x
		}
		if blank && start >= 0 {
			op := lines[R][start]
			var rows, cols []int64
			for r := 0; r < R; r++ {
				rows = append(rows, num(lines[r][start:x]))
			}
			for c := start; c < x; c++ {
				t := ""
				for r := 0; r < R; r++ {
					t += string(lines[r][c])
				}
				cols = append(cols, num(t))
			}
			p1 += apply(op, rows)
			p2 += apply(op, cols)
			start = -1
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
