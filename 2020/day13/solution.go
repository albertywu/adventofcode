// Part 1: min wait over buses. Part 2: sieve - extend timestamp by the running lcm until each bus lines up.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(string(data), "\n")
	t0, _ := strconv.ParseInt(lines[0], 10, 64)
	var offs, ids []int64
	for i, f := range strings.Split(lines[1], ",") {
		if f != "x" {
			b, _ := strconv.ParseInt(f, 10, 64)
			offs = append(offs, int64(i))
			ids = append(ids, b)
		}
	}
	var bw, bb int64 = -1, 0
	for _, b := range ids {
		w := (b - t0%b) % b
		if bw < 0 || w < bw {
			bw, bb = w, b
		}
	}
	fmt.Println(bw * bb)
	var t, step int64 = 0, 1
	for k, b := range ids {
		for (t+offs[k])%b != 0 {
			t += step
		}
		step *= b
	}
	fmt.Println(t)
}
