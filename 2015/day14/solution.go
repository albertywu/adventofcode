// Reindeer race: closed-form distance for part 1; part 2 simulates second by second awarding leaders a point.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

const T = 2503

type deer struct{ speed, fly, rest int }

func dist(d deer, t int) int {
	full, rem := t/(d.fly+d.rest), t%(d.fly+d.rest)
	return d.speed * (full*d.fly + min(rem, d.fly))
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	var ds []deer
	for _, line := range strings.Split(string(data), "\n") {
		m := re.FindAllString(line, -1)
		if len(m) < 3 {
			continue
		}
		a, _ := strconv.Atoi(m[0])
		b, _ := strconv.Atoi(m[1])
		c, _ := strconv.Atoi(m[2])
		ds = append(ds, deer{a, b, c})
	}
	best := 0
	for _, d := range ds {
		best = max(best, dist(d, T))
	}
	fmt.Println(best)
	pts := make([]int, len(ds))
	for t := 1; t <= T; t++ {
		lead := 0
		for _, d := range ds {
			lead = max(lead, dist(d, t))
		}
		for i, d := range ds {
			if dist(d, t) == lead {
				pts[i]++
			}
		}
	}
	top := 0
	for _, p := range pts {
		top = max(top, p)
	}
	fmt.Println(top)
}
