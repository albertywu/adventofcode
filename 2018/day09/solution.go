// Marble game on a circular doubly linked list stored in slices; part 2 is 100x more marbles.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

var players int

func play(last int) int {
	next := make([]int, last+1)
	prev := make([]int, last+1)
	scores := make([]int, players)
	cur := 0
	for m := 1; m <= last; m++ {
		if m%23 == 0 {
			for k := 0; k < 7; k++ {
				cur = prev[cur]
			}
			scores[m%players] += m + cur
			p, n := prev[cur], next[cur]
			next[p], prev[n] = n, p
			cur = n
		} else {
			a := next[cur]
			b := next[a]
			next[a], prev[m] = m, a
			next[m], prev[b] = b, m
			cur = m
		}
	}
	best := 0
	for _, s := range scores {
		best = max(best, s)
	}
	return best
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	m := regexp.MustCompile(`\d+`).FindAllString(string(data), -1)
	players, _ = strconv.Atoi(m[0])
	last, _ := strconv.Atoi(m[1])
	fmt.Println(play(last))
	fmt.Println(play(last * 100))
}
