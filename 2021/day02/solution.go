// Part 1: forward/down/up move position directly. Part 2: down/up change aim, forward also changes depth by aim*x.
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
	var h, d, h2, d2, aim int
	for _, l := range strings.Split(string(data), "\n") {
		f := strings.Fields(l)
		if len(f) != 2 {
			continue
		}
		x, _ := strconv.Atoi(f[1])
		switch f[0] {
		case "forward":
			h += x
			h2 += x
			d2 += aim * x
		case "down":
			d += x
			aim += x
		default:
			d -= x
			aim -= x
		}
	}
	fmt.Println(h * d)
	fmt.Println(h2 * d2)
}
