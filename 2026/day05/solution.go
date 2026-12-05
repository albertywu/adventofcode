// Day 5: BFS over microwave display values. Part 1: everything within 3 presses; part 2: closure with a 4-digit cap.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func atoi(s string) int64 {
	n, err := strconv.ParseInt(s, 10, 64)
	if err != nil {
		panic(err)
	}
	return n
}

func press(v int64, b string) int64 {
	switch {
	case b == "oct":
		return atoi(strconv.FormatInt(v, 8))
	case b == "bksp":
		s := strconv.FormatInt(v, 10)
		s = s[:len(s)-1]
		if s == "" {
			return 0
		}
		return atoi(s)
	case b[0] == '*':
		return v * atoi(b[1:])
	case b[0] == '/':
		return v / atoi(b[1:])
	case strings.Contains(b, "->"):
		parts := strings.Split(b, "->")
		return atoi(strings.ReplaceAll(strconv.FormatInt(v, 10), parts[0], parts[1]))
	}
	if v == 0 {
		return atoi(b)
	}
	return atoi(strconv.FormatInt(v, 10) + b)
}

func sum(set map[int64]bool) int64 {
	var s int64
	for v := range set {
		s += v
	}
	return s
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	var buttons []string
	for _, m := range regexp.MustCompile(`\[([^\]]+)\]`).FindAllStringSubmatch(string(data), -1) {
		buttons = append(buttons, m[1])
	}

	seen := map[int64]bool{0: true}
	cur := map[int64]bool{0: true}
	for i := 0; i < 3; i++ {
		next := map[int64]bool{}
		for v := range cur {
			for _, b := range buttons {
				next[press(v, b)] = true
			}
		}
		cur = next
		for v := range cur {
			seen[v] = true
		}
	}
	fmt.Println(sum(seen))

	seen = map[int64]bool{0: true}
	todo := []int64{0}
	for len(todo) > 0 {
		v := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		for _, b := range buttons {
			w := press(v, b)
			if w > 9999 { // would exceed four digits: button does nothing
				continue
			}
			if !seen[w] {
				seen[w] = true
				todo = append(todo, w)
			}
		}
	}
	fmt.Println(sum(seen))
}
