// Simulate the two elves on a digit scoreboard (byte slice).
// Part 1: ten scores after N recipes; part 2: index where the digits of N first appear.
package main

import (
	"bytes"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(data))
	n, _ := strconv.Atoi(s)
	target := make([]byte, len(s))
	for i := range s {
		target[i] = s[i] - '0'
	}
	tl := len(target)
	board := []byte{3, 7}
	a, b := 0, 1
	p1 := ""
	p2 := -1
	for p2 < 0 {
		t := board[a] + board[b]
		if t >= 10 {
			board = append(board, 1)
			if len(board) >= tl && bytes.Equal(board[len(board)-tl:], target) && p2 < 0 {
				p2 = len(board) - tl
			}
			t -= 10
		}
		board = append(board, t)
		if len(board) >= tl && bytes.Equal(board[len(board)-tl:], target) && p2 < 0 {
			p2 = len(board) - tl
		}
		a = (a + 1 + int(board[a])) % len(board)
		b = (b + 1 + int(board[b])) % len(board)
		if p1 == "" && len(board) >= n+10 {
			for _, d := range board[n : n+10] {
				p1 += string('0' + d)
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
