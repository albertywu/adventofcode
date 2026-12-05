// Day 2: a report is safe if strictly monotone with steps of 1-3; part 2 tries removing each level.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func safe(r []int) bool {
	inc, dec := true, true
	for i := 1; i < len(r); i++ {
		d := r[i] - r[i-1]
		if d < 1 || d > 3 {
			inc = false
		}
		if d > -1 || d < -3 {
			dec = false
		}
	}
	return inc || dec
}

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	p1, p2 := 0, 0
	for _, l := range strings.Split(string(data), "\n") {
		f := strings.Fields(l)
		if len(f) == 0 {
			continue
		}
		r := make([]int, len(f))
		for i, s := range f {
			r[i], _ = strconv.Atoi(s)
		}
		if safe(r) {
			p1++
		}
		for i := range r {
			t := append(append([]int{}, r[:i]...), r[i+1:]...)
			if safe(t) {
				p2++
				break
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
