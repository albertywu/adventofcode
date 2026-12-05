// Per keypad move, try horizontal-first and vertical-first (skipping the gap); memoised cost over N directional layers.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type pos struct{ r, c int }

func mk(rows []string) map[byte]pos {
	m := map[byte]pos{}
	for r, row := range rows {
		for i := 0; i < len(row); i++ {
			m[row[i]] = pos{r, i}
		}
	}
	return m
}

var num = mk([]string{"789", "456", "123", " 0A"})
var dir = mk([]string{" ^A", "<v>"})

func moves(pad map[byte]pos, a, b byte) []string {
	p1, p2, gap := pad[a], pad[b], pad[' ']
	vc, hc := "^", "<"
	if p2.r > p1.r {
		vc = "v"
	}
	if p2.c > p1.c {
		hc = ">"
	}
	v := strings.Repeat(vc, abs(p2.r-p1.r))
	h := strings.Repeat(hc, abs(p2.c-p1.c))
	var out []string
	if !(p1.r == gap.r && p2.c == gap.c) {
		out = append(out, h+v+"A")
	}
	if !(p2.r == gap.r && p1.c == gap.c) && v+h != h+v {
		out = append(out, v+h+"A")
	}
	return out
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

type key struct {
	s string
	d int
}

var memo = map[key]int{}

func cost(seq string, depth int) int {
	if depth == 0 {
		return len(seq)
	}
	k := key{seq, depth}
	if v, ok := memo[k]; ok {
		return v
	}
	s := "A" + seq
	t := 0
	for i := 0; i < len(seq); i++ {
		best := 1 << 62
		for _, m := range moves(dir, s[i], s[i+1]) {
			if c := cost(m, depth-1); c < best {
				best = c
			}
		}
		t += best
	}
	memo[k] = t
	return t
}

func solve(codes []string, robots int) int {
	total := 0
	for _, code := range codes {
		s := "A" + code
		n := 0
		for i := 0; i < len(code); i++ {
			best := 1 << 62
			for _, m := range moves(num, s[i], s[i+1]) {
				if c := cost(m, robots); c < best {
					best = c
				}
			}
			n += best
		}
		v, _ := strconv.Atoi(code[:len(code)-1])
		total += n * v
	}
	return total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	codes := strings.Fields(string(data))
	fmt.Println(solve(codes, 2))
	fmt.Println(solve(codes, 25))
}
