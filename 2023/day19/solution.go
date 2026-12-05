// Day 19: part 1 runs each part through the workflows; part 2 pushes (x,m,a,s) value ranges through, splitting at each rule.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type rule struct {
	cat  int // -1 = unconditional
	less bool
	val  int
	dest string
}

var flows = map[string][]rule{}

func catIndex(c byte) int { return strings.IndexByte("xmas", c) }

func accepted(part [4]int) bool {
	cur := "in"
	for cur != "A" && cur != "R" {
		for _, r := range flows[cur] {
			if r.cat < 0 || (r.less && part[r.cat] < r.val) || (!r.less && part[r.cat] > r.val) {
				cur = r.dest
				break
			}
		}
	}
	return cur == "A"
}

func count(cur string, rg [4][2]int) int64 {
	if cur == "R" {
		return 0
	}
	if cur == "A" {
		var n int64 = 1
		for _, r := range rg {
			n *= int64(r[1] - r[0] + 1)
		}
		return n
	}
	var n int64
	for _, r := range flows[cur] {
		if r.cat < 0 {
			return n + count(r.dest, rg)
		}
		lo, hi := rg[r.cat][0], rg[r.cat][1]
		var yes, no [2]int
		if r.less {
			yes, no = [2]int{lo, min(hi, r.val-1)}, [2]int{max(lo, r.val), hi}
		} else {
			yes, no = [2]int{max(lo, r.val+1), hi}, [2]int{lo, min(hi, r.val)}
		}
		if yes[0] <= yes[1] {
			nr := rg
			nr[r.cat] = yes
			n += count(r.dest, nr)
		}
		if no[0] > no[1] {
			return n
		}
		rg[r.cat] = no
	}
	return n
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	sections := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	for _, line := range strings.Split(sections[0], "\n") {
		line = strings.TrimSuffix(line, "}")
		i := strings.IndexByte(line, '{')
		var rules []rule
		for _, r := range strings.Split(line[i+1:], ",") {
			if !strings.Contains(r, ":") {
				rules = append(rules, rule{-1, false, 0, r})
				continue
			}
			p := strings.Split(r, ":")
			v, _ := strconv.Atoi(p[0][2:])
			rules = append(rules, rule{catIndex(p[0][0]), p[0][1] == '<', v, p[1]})
		}
		flows[line[:i]] = rules
	}
	total := 0
	for _, line := range strings.Split(sections[1], "\n") {
		var part [4]int
		for _, kv := range strings.Split(strings.Trim(strings.TrimSpace(line), "{}"), ",") {
			v, _ := strconv.Atoi(kv[2:])
			part[catIndex(kv[0])] = v
		}
		if accepted(part) {
			total += part[0] + part[1] + part[2] + part[3]
		}
	}
	fmt.Println(total)
	fmt.Println(count("in", [4][2]int{{1, 4000}, {1, 4000}, {1, 4000}, {1, 4000}}))
}
