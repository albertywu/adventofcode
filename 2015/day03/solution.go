// Day 3: walk and record visited coordinates; part 2 alternates moves between Santa and Robo-Santa.
package main

import (
	"fmt"
	"os"
	"strings"
)

type pt struct{ x, y int }

func houses(s string, n int) int {
	pos := make([]pt, n)
	seen := map[pt]bool{{0, 0}: true}
	for i, c := range s {
		p := &pos[i%n]
		switch c {
		case '^':
			p.y++
		case 'v':
			p.y--
		case '>':
			p.x++
		case '<':
			p.x--
		}
		seen[*p] = true
	}
	return len(seen)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(b))
	fmt.Println(houses(s, 1))
	fmt.Println(houses(s, 2))
}
