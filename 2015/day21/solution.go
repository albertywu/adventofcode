// Enumerate all equipment loadouts; min cost that wins (part 1), max cost that loses (part 2).
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

type item [3]int

func ceil(a, b int) int { return (a + b - 1) / b }
func mx(a, b int) int {
	if a > b {
		return a
	}
	return b
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	b, _ := os.ReadFile(p)
	var v []int
	for _, s := range regexp.MustCompile(`\d+`).FindAllString(string(b), -1) {
		n, _ := strconv.Atoi(s)
		v = append(v, n)
	}
	bh, bd, ba := v[0], v[1], v[2]
	W := []item{{8, 4, 0}, {10, 5, 0}, {25, 6, 0}, {40, 7, 0}, {74, 8, 0}}
	A := []item{{0, 0, 0}, {13, 0, 1}, {31, 0, 2}, {53, 0, 3}, {75, 0, 4}, {102, 0, 5}}
	R := []item{{25, 1, 0}, {50, 2, 0}, {100, 3, 0}, {20, 0, 1}, {40, 0, 2}, {80, 0, 3}}
	best, worst := 1<<30, 0
	for _, w := range W {
		for _, a := range A {
			for m := 0; m < 64; m++ {
				items := []item{w, a}
				for i := 0; i < 6; i++ {
					if m>>i&1 == 1 {
						items = append(items, R[i])
					}
				}
				if len(items) > 4 {
					continue
				}
				var t item
				for _, it := range items {
					for k := 0; k < 3; k++ {
						t[k] += it[k]
					}
				}
				pt := ceil(bh, mx(1, t[1]-ba))
				bt := ceil(100, mx(1, bd-t[2]))
				if pt <= bt {
					if t[0] < best {
						best = t[0]
					}
				} else if t[0] > worst {
					worst = t[0]
				}
			}
		}
	}
	fmt.Println(best)
	fmt.Println(worst)
}
