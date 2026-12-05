// DFS over the cave graph counting paths start->end; big caves repeat, small caves once.
// Part 2 allows a single small cave (not start/end) to be visited twice.
package main

import (
	"fmt"
	"os"
	"strings"
)

var adj = map[string][]string{}
var seen = map[string]bool{}

func count(node string, twice bool) int {
	if node == "end" {
		return 1
	}
	total := 0
	for _, nxt := range adj[node] {
		if nxt == "start" {
			continue
		}
		small := nxt == strings.ToLower(nxt)
		if small && seen[nxt] {
			if twice {
				total += count(nxt, false)
			}
		} else if small {
			seen[nxt] = true
			total += count(nxt, twice)
			seen[nxt] = false
		} else {
			total += count(nxt, twice)
		}
	}
	return total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, l := range strings.Fields(string(data)) {
		p := strings.Split(l, "-")
		adj[p[0]] = append(adj[p[0]], p[1])
		adj[p[1]] = append(adj[p[1]], p[0])
	}
	seen["start"] = true
	fmt.Println(count("start", false))
	fmt.Println(count("start", true))
}
