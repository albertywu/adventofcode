// Summed-area table over the 300x300 power grid; check every square size for the maximum total.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

const N = 300

var sat [N + 1][N + 1]int

func best(lo, hi int) (int, int, int) {
	bt, bx, by, bs := -1<<60, 0, 0, 0
	for s := lo; s <= hi; s++ {
		for y := s; y <= N; y++ {
			for x := s; x <= N; x++ {
				t := sat[y][x] - sat[y-s][x] - sat[y][x-s] + sat[y-s][x-s]
				if t > bt {
					bt, bx, by, bs = t, x-s+1, y-s+1, s
				}
			}
		}
	}
	return bx, by, bs
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	serial, _ := strconv.Atoi(strings.TrimSpace(string(data)))
	for y := 1; y <= N; y++ {
		for x := 1; x <= N; x++ {
			rack := x + 10
			p := (rack*y+serial)*rack/100%10 - 5
			sat[y][x] = p + sat[y-1][x] + sat[y][x-1] - sat[y-1][x-1]
		}
	}
	x, y, _ := best(3, 3)
	fmt.Printf("%d,%d\n", x, y)
	x, y, s := best(1, N)
	fmt.Printf("%d,%d,%d\n", x, y, s)
}
