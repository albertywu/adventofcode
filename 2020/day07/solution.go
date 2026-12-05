// Day 7: bag containment graph; part 1 counts ancestors of "shiny gold", part 2 counts bags inside it (memoised DFS).
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type content struct {
	n    int
	name string
}

var rules = map[string][]content{}
var goldMemo = map[string]bool{}
var inMemo = map[string]int{}

func holdsGold(c string) bool {
	if v, ok := goldMemo[c]; ok {
		return v
	}
	r := false
	for _, k := range rules[c] {
		if k.name == "shiny gold" || holdsGold(k.name) {
			r = true
			break
		}
	}
	goldMemo[c] = r
	return r
}

func inside(c string) int {
	if v, ok := inMemo[c]; ok {
		return v
	}
	s := 0
	for _, k := range rules[c] {
		s += k.n * (1 + inside(k.name))
	}
	inMemo[c] = s
	return s
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`(\d+) (\w+ \w+) bag`)
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		outer := strings.Split(line, " bags contain")[0]
		rules[outer] = nil
		for _, m := range re.FindAllStringSubmatch(line, -1) {
			n, _ := strconv.Atoi(m[1])
			rules[outer] = append(rules[outer], content{n, m[2]})
		}
	}
	p1 := 0
	for c := range rules {
		if holdsGold(c) {
			p1++
		}
	}
	fmt.Println(p1)
	fmt.Println(inside("shiny gold"))
}
