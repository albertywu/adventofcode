// Layer d with range r catches a packet delayed by t iff (t+d) % (2*(r-1)) == 0.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	var depth, period, rng []int
	for _, l := range strings.Split(string(data), "\n") {
		var d, r int
		if n, _ := fmt.Sscanf(l, "%d: %d", &d, &r); n == 2 {
			p := 2 * (r - 1)
			if p < 1 {
				p = 1
			}
			depth = append(depth, d)
			rng = append(rng, r)
			period = append(period, p)
		}
	}
	p1 := 0
	for i := range depth {
		if depth[i]%period[i] == 0 {
			p1 += depth[i] * rng[i]
		}
	}
	t := 0
	for {
		ok := true
		for i := range depth {
			if (t+depth[i])%period[i] == 0 {
				ok = false
				break
			}
		}
		if ok {
			break
		}
		t++
	}
	fmt.Println(p1)
	fmt.Println(t)
}
