// Apply the scramble ops directly; part 2 finds the unscrambled password by trying all permutations.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var ops [][]string

func rotRight(s []byte, k int) []byte {
	n := len(s)
	k = ((k % n) + n) % n
	return append(append([]byte{}, s[n-k:]...), s[:n-k]...)
}

func index(s []byte, c string) int { return strings.IndexByte(string(s), c[0]) }

func scramble(str string) string {
	s := []byte(str)
	for _, o := range ops {
		switch {
		case o[0] == "swap" && o[1] == "position":
			x, _ := strconv.Atoi(o[2])
			y, _ := strconv.Atoi(o[5])
			s[x], s[y] = s[y], s[x]
		case o[0] == "swap":
			x, y := index(s, o[2]), index(s, o[5])
			s[x], s[y] = s[y], s[x]
		case o[0] == "rotate" && o[1] == "left":
			k, _ := strconv.Atoi(o[2])
			s = rotRight(s, -k)
		case o[0] == "rotate" && o[1] == "right":
			k, _ := strconv.Atoi(o[2])
			s = rotRight(s, k)
		case o[0] == "rotate":
			i := index(s, o[6])
			k := 1 + i
			if i >= 4 {
				k++
			}
			s = rotRight(s, k)
		case o[0] == "reverse":
			x, _ := strconv.Atoi(o[2])
			y, _ := strconv.Atoi(o[4])
			for ; x < y; x, y = x+1, y-1 {
				s[x], s[y] = s[y], s[x]
			}
		default:
			x, _ := strconv.Atoi(o[2])
			y, _ := strconv.Atoi(o[5])
			c := s[x]
			t := append(append([]byte{}, s[:x]...), s[x+1:]...)
			s = append(append(append([]byte{}, t[:y]...), c), t[y:]...)
		}
	}
	return string(s)
}

func find(target, cur, rest string) string {
	if rest == "" {
		if scramble(cur) == target {
			return cur
		}
		return ""
	}
	for i := range rest {
		if r := find(target, cur+rest[i:i+1], rest[:i]+rest[i+1:]); r != "" {
			return r
		}
	}
	return ""
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		ops = append(ops, strings.Fields(l))
	}
	fmt.Println(scramble("abcdefgh"))
	fmt.Println(find("fbgdceah", "", "abcdefgh"))
}
