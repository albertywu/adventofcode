// Day 6: 1000x1000 grid; part 1 on/off/toggle booleans, part 2 brightness (+1, -1 floored at 0, +2).
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	f, _ := os.Open(path)
	defer f.Close()
	on := make([]bool, 1e6)
	bright := make([]int, 1e6)
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := sc.Text()
		var cmd string
		switch {
		case strings.HasPrefix(line, "turn on "):
			cmd, line = "on", line[len("turn on "):]
		case strings.HasPrefix(line, "turn off "):
			cmd, line = "off", line[len("turn off "):]
		case strings.HasPrefix(line, "toggle "):
			cmd, line = "toggle", line[len("toggle "):]
		default:
			continue
		}
		var x1, y1, x2, y2 int
		fmt.Sscanf(line, "%d,%d through %d,%d", &x1, &y1, &x2, &y2)
		for x := x1; x <= x2; x++ {
			for y := y1; y <= y2; y++ {
				i := x*1000 + y
				switch cmd {
				case "on":
					on[i] = true
					bright[i]++
				case "off":
					on[i] = false
					if bright[i] > 0 {
						bright[i]--
					}
				default:
					on[i] = !on[i]
					bright[i] += 2
				}
			}
		}
	}
	lit, total := 0, 0
	for i := range on {
		if on[i] {
			lit++
		}
		total += bright[i]
	}
	fmt.Println(lit)
	fmt.Println(total)
}
