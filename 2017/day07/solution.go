// Part 1: the root is the program nobody holds up. Part 2: walk down into the odd-weight subtree
// until its children are balanced; that node's weight must change by the difference of totals.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

var (
	weight = map[string]int{}
	kids   = map[string][]string{}
	total  = map[string]int{}
)

func tot(n string) int {
	t := weight[n]
	for _, c := range kids[n] {
		t += tot(c)
	}
	total[n] = t
	return t
}

// imbalance returns the common child total and the odd child if n's children are unbalanced.
func imbalance(n string) (int, string, bool) {
	counts := map[int]int{}
	for _, c := range kids[n] {
		counts[total[c]]++
	}
	if len(counts) < 2 {
		return 0, "", false
	}
	good := 0
	for t, k := range counts {
		if k > 1 {
			good = t
		}
	}
	for _, c := range kids[n] {
		if total[c] != good {
			return good, c, true
		}
	}
	return 0, "", false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	nameRe := regexp.MustCompile(`[a-z]+`)
	numRe := regexp.MustCompile(`\d+`)
	var order []string
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		names := nameRe.FindAllString(l, -1)
		weight[names[0]], _ = strconv.Atoi(numRe.FindString(l))
		kids[names[0]] = names[1:]
		order = append(order, names[0])
	}
	held := map[string]bool{}
	for _, cs := range kids {
		for _, c := range cs {
			held[c] = true
		}
	}
	root := ""
	for _, n := range order {
		if !held[n] {
			root = n
		}
	}
	tot(root)
	want, node, _ := imbalance(root)
	for {
		w, nx, ok := imbalance(node)
		if !ok {
			break
		}
		want, node = w, nx
	}
	fmt.Println(root)
	fmt.Println(weight[node] + want - total[node])
}
