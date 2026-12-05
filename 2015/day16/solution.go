// Aunt Sue: filter by the known readings; part 2 uses ">" for cats/trees and "<" for pomeranians/goldfish.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

var ticker = map[string]int{"children": 3, "cats": 7, "samoyeds": 2, "pomeranians": 3, "akitas": 0,
	"vizslas": 0, "goldfish": 5, "trees": 3, "cars": 2, "perfumes": 1}

func ok(k string, v int, part2 bool) bool {
	if part2 && (k == "cats" || k == "trees") {
		return v > ticker[k]
	}
	if part2 && (k == "pomeranians" || k == "goldfish") {
		return v < ticker[k]
	}
	return v == ticker[k]
}

type prop struct {
	k string
	v int
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	head := regexp.MustCompile(`^Sue (\d+): (.*)`)
	pair := regexp.MustCompile(`(\w+): (\d+)`)
	ids := []int{}
	sues := [][]prop{}
	for _, line := range strings.Split(string(data), "\n") {
		m := head.FindStringSubmatch(line)
		if m == nil {
			continue
		}
		id, _ := strconv.Atoi(m[1])
		var props []prop
		for _, p := range pair.FindAllStringSubmatch(m[2], -1) {
			v, _ := strconv.Atoi(p[2])
			props = append(props, prop{p[1], v})
		}
		ids = append(ids, id)
		sues = append(sues, props)
	}
	for _, part2 := range []bool{false, true} {
		for i, props := range sues {
			good := true
			for _, p := range props {
				if !ok(p.k, p.v, part2) {
					good = false
					break
				}
			}
			if good {
				fmt.Println(ids[i])
				break
			}
		}
	}
}
