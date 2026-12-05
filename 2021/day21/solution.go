// Part 1: direct simulation with the deterministic die. Part 2: memoized count of universes per (pos, score) state.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type key struct{ me, other, ms, os int }

var memo = map[key][2]int64{}
var sums []int

// wins returns universes won by [player about to move, the other player].
func wins(me, other, myScore, otherScore int) [2]int64 {
	k := key{me, other, myScore, otherScore}
	if v, ok := memo[k]; ok {
		return v
	}
	var total [2]int64
	for _, s := range sums {
		np := (me+s-1)%10 + 1
		ns := myScore + np
		if ns >= 21 {
			total[0]++
		} else {
			r := wins(other, np, otherScore, ns)
			total[0] += r[1]
			total[1] += r[0]
		}
	}
	memo[k] = total
	return total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	p1, _ := strconv.Atoi(strings.Split(lines[0], ": ")[1])
	p2, _ := strconv.Atoi(strings.Split(lines[1], ": ")[1])

	pos, score := [2]int{p1, p2}, [2]int{}
	rolls, die, turn := 0, 0, 0
	for score[0] < 1000 && score[1] < 1000 {
		move := 0
		for i := 0; i < 3; i++ {
			die = die%100 + 1
			move += die
		}
		rolls += 3
		pos[turn] = (pos[turn]+move-1)%10 + 1
		score[turn] += pos[turn]
		turn ^= 1
	}
	lo := score[0]
	if score[1] < lo {
		lo = score[1]
	}
	fmt.Println(lo * rolls)

	for a := 1; a <= 3; a++ {
		for b := 1; b <= 3; b++ {
			for c := 1; c <= 3; c++ {
				sums = append(sums, a+b+c)
			}
		}
	}
	w := wins(p1, p2, 0, 0)
	if w[1] > w[0] {
		w[0] = w[1]
	}
	fmt.Println(w[0])
}
