// Walk the regex with a stack of branch start rooms, recording the distance of each room
// (min of existing, previous room + 1). Part 1: max distance; part 2: rooms >= 1000 doors away.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ x, y int }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	rx := strings.TrimSpace(string(data))
	moves := map[rune]pt{'N': {0, -1}, 'S': {0, 1}, 'E': {1, 0}, 'W': {-1, 0}}
	dist := map[pt]int{{0, 0}: 0}
	var stack []pt
	pos := pt{}
	for _, ch := range rx[1 : len(rx)-1] {
		if m, ok := moves[ch]; ok {
			d := dist[pos]
			pos = pt{pos.x + m.x, pos.y + m.y}
			if old, seen := dist[pos]; !seen || d+1 < old {
				dist[pos] = d + 1
			}
		} else if ch == '(' {
			stack = append(stack, pos)
		} else if ch == '|' {
			pos = stack[len(stack)-1]
		} else if ch == ')' {
			pos = stack[len(stack)-1]
			stack = stack[:len(stack)-1]
		}
	}
	maxD, far := 0, 0
	for _, d := range dist {
		maxD = max(maxD, d)
		if d >= 1000 {
			far++
		}
	}
	fmt.Println(maxD)
	fmt.Println(far)
}
