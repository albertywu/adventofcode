// Day 8: follow L/R instructions through a node graph. Part 2: each ghost's cycle length to a Z node; answer = LCM.
package main

import (
	"fmt"
	"os"
	"strings"
)

var ins string
var g = map[string][2]string{}

func steps(node string, done func(string) bool) int {
	n := 0
	for !done(node) {
		if ins[n%len(ins)] == 'L' {
			node = g[node][0]
		} else {
			node = g[node][1]
		}
		n++
	}
	return n
}

func gcd(a, b int) int {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	ins = parts[0]
	for _, l := range strings.Split(parts[1], "\n") {
		kv := strings.Split(l, " = ")
		lr := strings.Split(strings.Trim(kv[1], "()"), ", ")
		g[kv[0]] = [2]string{lr[0], lr[1]}
	}
	if _, ok := g["AAA"]; ok {
		fmt.Println(steps("AAA", func(s string) bool { return s == "ZZZ" }))
	} else {
		fmt.Println(0)
	}
	l := 1
	for k := range g {
		if strings.HasSuffix(k, "A") {
			n := steps(k, func(s string) bool { return strings.HasSuffix(s, "Z") })
			l = l / gcd(l, n) * n
		}
	}
	fmt.Println(l)
}
