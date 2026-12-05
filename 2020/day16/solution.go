// Part 1: sum values valid for no rule. Part 2: per-column candidate rules, resolved by repeated elimination.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type rule struct {
	name       string
	a, b, c, d int
}

func (r rule) ok(v int) bool { return (r.a <= v && v <= r.b) || (r.c <= v && v <= r.d) }

func nums(s string) []int {
	var out []int
	for _, m := range regexp.MustCompile(`\d+`).FindAllString(s, -1) {
		v, _ := strconv.Atoi(m)
		out = append(out, v)
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	sec := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	var rules []rule
	for _, l := range strings.Split(sec[0], "\n") {
		p := strings.Split(l, ": ")
		n := nums(p[1])
		rules = append(rules, rule{p[0], n[0], n[1], n[2], n[3]})
	}
	mine := nums(strings.Split(sec[1], "\n")[1])
	var valid [][]int
	errRate := 0
	for _, l := range strings.Split(sec[2], "\n")[1:] {
		t := nums(l)
		good := true
		for _, v := range t {
			any := false
			for _, r := range rules {
				if r.ok(v) {
					any = true
					break
				}
			}
			if !any {
				errRate += v
				good = false
			}
		}
		if good {
			valid = append(valid, t)
		}
	}
	fmt.Println(errRate)
	n := len(rules)
	cand := make([][]bool, n)
	for c := 0; c < n; c++ {
		cand[c] = make([]bool, n)
		for i, r := range rules {
			cand[c][i] = true
			for _, t := range valid {
				if !r.ok(t[c]) {
					cand[c][i] = false
					break
				}
			}
		}
	}
	count := func(c int) (int, int) {
		k, last := 0, -1
		for i, b := range cand[c] {
			if b {
				k++
				last = i
			}
		}
		return k, last
	}
	assigned := make([]int, n)
	for i := range assigned {
		assigned[i] = -1
	}
	for done := 0; done < n; done++ {
		for c := 0; c < n; c++ {
			if k, r := count(c); k == 1 && assigned[c] < 0 {
				assigned[c] = r
				for o := 0; o < n; o++ {
					if o != c {
						cand[o][r] = false
					}
				}
				break
			}
		}
	}
	prod := 1
	for c, r := range assigned {
		if strings.HasPrefix(rules[r].name, "departure") {
			prod *= mine[c]
		}
	}
	fmt.Println(prod)
}
