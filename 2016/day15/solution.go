// Brute-force press time t: disc i (1-based) needs (start + t + i) % size == 0. Part 2 adds an 11-slot disc at 0.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type disc struct{ n, p int }

func firstTime(ds []disc) int {
	for t := 0; ; t++ {
		ok := true
		for i, d := range ds {
			if (d.p+t+i+1)%d.n != 0 {
				ok = false
				break
			}
		}
		if ok {
			return t
		}
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	var ds []disc
	for _, l := range strings.Split(strings.TrimSpace(string(b)), "\n") {
		m := re.FindAllString(l, -1)
		n, _ := strconv.Atoi(m[1])
		p, _ := strconv.Atoi(m[3])
		ds = append(ds, disc{n, p})
	}
	fmt.Println(firstTime(ds))
	fmt.Println(firstTime(append(ds, disc{11, 0})))
}
