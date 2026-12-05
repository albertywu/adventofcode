// Matcher returning the set of reachable end positions per rule (handles the recursive part-2 rules 8 and 11).
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type rule struct {
	lit  string
	alts [][]int
}

var rules map[int]*rule

func ends(s string, r, pos int) map[int]bool {
	ru := rules[r]
	out := map[int]bool{}
	if ru.lit != "" {
		if strings.HasPrefix(s[pos:], ru.lit) {
			out[pos+1] = true
		}
		return out
	}
	for _, alt := range ru.alts {
		cur := map[int]bool{pos: true}
		for _, sub := range alt {
			next := map[int]bool{}
			for p := range cur {
				for e := range ends(s, sub, p) {
					next[e] = true
				}
			}
			cur = next
			if len(cur) == 0 {
				break
			}
		}
		for e := range cur {
			out[e] = true
		}
	}
	return out
}

func count(msgs []string) int {
	n := 0
	for _, m := range msgs {
		if ends(m, 0, 0)[len(m)] {
			n++
		}
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	msgs := strings.Split(parts[1], "\n")
	rules = map[int]*rule{}
	for _, l := range strings.Split(parts[0], "\n") {
		kv := strings.Split(l, ": ")
		k, _ := strconv.Atoi(kv[0])
		r := &rule{}
		if strings.HasPrefix(kv[1], "\"") {
			r.lit = kv[1][1:2]
		} else {
			for _, alt := range strings.Split(kv[1], " | ") {
				var seq []int
				for _, f := range strings.Fields(alt) {
					v, _ := strconv.Atoi(f)
					seq = append(seq, v)
				}
				r.alts = append(r.alts, seq)
			}
		}
		rules[k] = r
	}
	fmt.Println(count(msgs))
	rules[8] = &rule{alts: [][]int{{42}, {42, 8}}}
	rules[11] = &rule{alts: [][]int{{42, 31}, {42, 11, 31}}}
	fmt.Println(count(msgs))
}
