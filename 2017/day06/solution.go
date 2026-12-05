// Redistribute the fullest bank (first on ties) until a configuration repeats.
// Part 1: steps until the first repeat; part 2: length of the cycle.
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
	var b []int
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.Atoi(f)
		b = append(b, v)
	}
	seen := map[string]int{}
	key := func() string { return fmt.Sprint(b) }
	step := 0
	for {
		if _, ok := seen[key()]; ok {
			break
		}
		seen[key()] = step
		i := 0
		for j := range b {
			if b[j] > b[i] {
				i = j
			}
		}
		n := b[i]
		b[i] = 0
		for k := 1; k <= n; k++ {
			b[(i+k)%len(b)]++
		}
		step++
	}
	fmt.Println(step)
	fmt.Println(step - seen[key()])
}
