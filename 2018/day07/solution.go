// Topological order picking the alphabetically first ready step; part 2 simulates workers with an event clock.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	deps := map[byte]map[byte]bool{}
	for _, l := range strings.Split(string(data), "\n") {
		w := strings.Fields(l)
		if len(w) > 7 {
			a, b := w[1][0], w[7][0]
			if deps[b] == nil {
				deps[b] = map[byte]bool{}
			}
			if deps[a] == nil {
				deps[a] = map[byte]bool{}
			}
			deps[b][a] = true
		}
	}
	var steps []byte
	for s := range deps {
		steps = append(steps, s)
	}
	sort.Slice(steps, func(i, j int) bool { return steps[i] < steps[j] })
	ready := func(done, started map[byte]bool) []byte {
		var r []byte
		for _, x := range steps {
			if started[x] {
				continue
			}
			ok := true
			for d := range deps[x] {
				if !done[d] {
					ok = false
				}
			}
			if ok {
				r = append(r, x)
			}
		}
		return r
	}

	done := map[byte]bool{}
	order := ""
	for len(order) < len(steps) {
		s := ready(done, done)[0]
		done[s] = true
		order += string(s)
	}
	fmt.Println(order)

	workers, base := 2, 0 // the example uses 2 workers, no base time
	if len(steps) > 6 {
		workers, base = 5, 60
	}
	type job struct {
		finish int
		step   byte
	}
	done = map[byte]bool{}
	started := map[byte]bool{}
	var running []job
	t := 0
	for len(done) < len(steps) {
		rd := ready(done, started)
		for len(rd) > 0 && len(running) < workers {
			s := rd[0]
			rd = rd[1:]
			started[s] = true
			running = append(running, job{t + base + int(s) - 64, s})
		}
		sort.Slice(running, func(i, j int) bool {
			if running[i].finish != running[j].finish {
				return running[i].finish < running[j].finish
			}
			return running[i].step < running[j].step
		})
		t = running[0].finish
		done[running[0].step] = true
		running = running[1:]
	}
	fmt.Println(t)
}
