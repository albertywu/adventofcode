// Snailfish numbers as a flat list of (value, depth); explode/split act on the list, magnitude collapses deepest pairs.
package main

import (
	"fmt"
	"os"
	"strings"
)

type el struct{ v, d int }

func parse(line string) []el {
	var out []el
	depth := 0
	for _, c := range line {
		switch {
		case c == '[':
			depth++
		case c == ']':
			depth--
		case c >= '0' && c <= '9':
			out = append(out, el{int(c - '0'), depth})
		}
	}
	return out
}

func reduce(n []el) []el {
	for {
		changed := false
		for i := range n {
			if n[i].d > 4 {
				if i > 0 {
					n[i-1].v += n[i].v
				}
				if i+2 < len(n) {
					n[i+2].v += n[i+1].v
				}
				n[i] = el{0, n[i].d - 1}
				n = append(n[:i+1], n[i+2:]...)
				changed = true
				break
			}
		}
		if changed {
			continue
		}
		for i := range n {
			if n[i].v >= 10 {
				v, d := n[i].v, n[i].d
				n = append(n[:i+1], append([]el{{v - v/2, d + 1}}, n[i+1:]...)...)
				n[i] = el{v / 2, d + 1}
				changed = true
				break
			}
		}
		if !changed {
			return n
		}
	}
}

func add(a, b []el) []el {
	n := make([]el, 0, len(a)+len(b))
	for _, x := range append(append([]el{}, a...), b...) {
		n = append(n, el{x.v, x.d + 1})
	}
	return reduce(n)
}

func magnitude(num []el) int {
	n := append([]el{}, num...)
	for len(n) > 1 {
		for i := 0; i+1 < len(n); i++ {
			if n[i].d == n[i+1].d {
				n[i] = el{3*n[i].v + 2*n[i+1].v, n[i].d - 1}
				n = append(n[:i+1], n[i+2:]...)
				break
			}
		}
	}
	return n[0].v
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var nums [][]el
	for _, l := range strings.Fields(string(data)) {
		nums = append(nums, parse(l))
	}
	total := nums[0]
	for _, x := range nums[1:] {
		total = add(total, x)
	}
	fmt.Println(magnitude(total))
	best := 0
	for i := range nums {
		for j := range nums {
			if i != j {
				if m := magnitude(add(nums[i], nums[j])); m > best {
					best = m
				}
			}
		}
	}
	fmt.Println(best)
}
