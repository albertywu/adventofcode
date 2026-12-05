// Part 1: count outputs of length 2,3,4,7 (digits 1,7,4,8). Part 2: a digit is identified by the sum, over its
// segments, of how often each segment appears among the 10 patterns (this score is unique per digit).
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	std := []string{"abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"}
	var stdFreq [7]int
	for _, s := range std {
		for _, c := range s {
			stdFreq[c-'a']++
		}
	}
	score := map[int]int{}
	for d, s := range std {
		t := 0
		for _, c := range s {
			t += stdFreq[c-'a']
		}
		score[t] = d
	}
	p1, p2 := 0, 0
	for _, l := range strings.Split(string(data), "\n") {
		parts := strings.Split(l, "|")
		if len(parts) != 2 {
			continue
		}
		pats, outs := strings.Fields(parts[0]), strings.Fields(parts[1])
		var freq [7]int
		for _, p := range pats {
			for _, c := range p {
				freq[c-'a']++
			}
		}
		v := 0
		for _, o := range outs {
			if n := len(o); n == 2 || n == 3 || n == 4 || n == 7 {
				p1++
			}
			t := 0
			for _, c := range o {
				t += freq[c-'a']
			}
			v = v*10 + score[t]
		}
		p2 += v
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
