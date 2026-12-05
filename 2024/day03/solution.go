// Day 3: scan for mul(a,b)/do()/don't() with a regex; part 2 honours the enable flag.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	re := regexp.MustCompile(`mul\((\d{1,3}),(\d{1,3})\)|do\(\)|don't\(\)`)
	p1, p2, on := 0, 0, true
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		switch m[0] {
		case "do()":
			on = true
		case "don't()":
			on = false
		default:
			a, _ := strconv.Atoi(m[1])
			b, _ := strconv.Atoi(m[2])
			p1 += a * b
			if on {
				p2 += a * b
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
