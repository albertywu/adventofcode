// Count paths in a DAG with memoization; part 2 multiplies segment counts through fft and dac (either order).
package main

import (
	"fmt"
	"os"
	"strings"
)

var g = map[string][]string{}
var memo = map[[2]string]int64{}

func paths(a, b string) int64 {
	if a == b {
		return 1
	}
	k := [2]string{a, b}
	if v, ok := memo[k]; ok {
		return v
	}
	var s int64
	for _, c := range g[a] {
		s += paths(c, b)
	}
	memo[k] = s
	return s
}

func via(a, b, c, d string) int64 { return paths(a, b) * paths(b, c) * paths(c, d) }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		p := strings.SplitN(l, ":", 2)
		g[strings.TrimSpace(p[0])] = strings.Fields(p[1])
	}
	fmt.Println(paths("you", "out"))
	fmt.Println(via("svr", "fft", "dac", "out") + via("svr", "dac", "fft", "out"))
}
