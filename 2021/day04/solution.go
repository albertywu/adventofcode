// Simulate bingo: draw numbers, mark boards, record each board's win in order. Score = sum of unmarked * last draw.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type board struct {
	v   [5][5]int
	m   [5][5]bool
	won bool
}

func (b *board) wins() bool {
	for i := 0; i < 5; i++ {
		row, col := true, true
		for j := 0; j < 5; j++ {
			row = row && b.m[i][j]
			col = col && b.m[j][i]
		}
		if row || col {
			return true
		}
	}
	return false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	blocks := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	var draws []int
	for _, s := range strings.Split(blocks[0], ",") {
		n, _ := strconv.Atoi(s)
		draws = append(draws, n)
	}
	var boards []*board
	for _, blk := range blocks[1:] {
		b := &board{}
		for r, l := range strings.Split(blk, "\n") {
			for c, f := range strings.Fields(l) {
				b.v[r][c], _ = strconv.Atoi(f)
			}
		}
		boards = append(boards, b)
	}
	var scores []int
	for _, d := range draws {
		for _, b := range boards {
			if b.won {
				continue
			}
			for r := 0; r < 5; r++ {
				for c := 0; c < 5; c++ {
					if b.v[r][c] == d {
						b.m[r][c] = true
					}
				}
			}
			if b.wins() {
				b.won = true
				s := 0
				for r := 0; r < 5; r++ {
					for c := 0; c < 5; c++ {
						if !b.m[r][c] {
							s += b.v[r][c]
						}
					}
				}
				scores = append(scores, s*d)
			}
		}
	}
	fmt.Println(scores[0])
	fmt.Println(scores[len(scores)-1])
}
