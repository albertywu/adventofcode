// Fuel = mass/3-2; part 2 repeats on the fuel itself until non-positive.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func fuel(m int) int { return m/3 - 2 }

func total(m int) int {
	t := 0
	for f := fuel(m); f > 0; f = fuel(f) {
		t += f
	}
	return t
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, s := range strings.Fields(string(data)) {
		m, _ := strconv.Atoi(s)
		p1 += fuel(m)
		p2 += total(m)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
