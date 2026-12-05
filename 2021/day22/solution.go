// Signed cuboids: each new cuboid cancels its overlap with every existing one (inclusion-exclusion), then adds itself if "on".
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type box [6]int // x0, x1, y0, y1, z0, z1 inclusive
type signed struct {
	sign int
	b    box
}
type step struct {
	on bool
	b  box
}

func run(steps []step) int {
	var cubes []signed
	for _, s := range steps {
		var added []signed
		for _, c := range cubes {
			var o box
			for i := 0; i < 6; i += 2 {
				o[i] = max(s.b[i], c.b[i])
				o[i+1] = min(s.b[i+1], c.b[i+1])
			}
			if o[0] <= o[1] && o[2] <= o[3] && o[4] <= o[5] {
				added = append(added, signed{-c.sign, o})
			}
		}
		if s.on {
			added = append(added, signed{1, s.b})
		}
		cubes = append(cubes, added...)
	}
	total := 0
	for _, c := range cubes {
		total += c.sign * (c.b[1] - c.b[0] + 1) * (c.b[3] - c.b[2] + 1) * (c.b[5] - c.b[4] + 1)
	}
	return total
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	var steps, init []step
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		var b box
		for i, m := range re.FindAllString(l, -1) {
			b[i], _ = strconv.Atoi(m)
		}
		steps = append(steps, step{strings.HasPrefix(l, "on"), b})
		c := b
		for i := 0; i < 6; i += 2 {
			c[i] = max(-50, c[i])
			c[i+1] = min(50, c[i+1])
		}
		if c[0] <= c[1] && c[2] <= c[3] && c[4] <= c[5] {
			init = append(init, step{strings.HasPrefix(l, "on"), c})
		}
	}
	fmt.Println(run(init))
	fmt.Println(run(steps))
}
