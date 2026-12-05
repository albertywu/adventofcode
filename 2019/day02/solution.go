// Intcode (add/mul/halt); part 2 searches noun/verb in 0..99 for the target output.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var prog []int

func run(noun, verb int) int {
	m := append([]int(nil), prog...)
	m[1], m[2] = noun, verb
	for ip := 0; m[ip] != 99; ip += 4 {
		a, b, c := m[ip+1], m[ip+2], m[ip+3]
		if m[ip] == 1 {
			m[c] = m[a] + m[b]
		} else {
			m[c] = m[a] * m[b]
		}
	}
	return m[0]
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		v, _ := strconv.Atoi(s)
		prog = append(prog, v)
	}
	fmt.Println(run(12, 2))
	for n := 0; n < 100; n++ {
		for v := 0; v < 100; v++ {
			if run(n, v) == 19690720 {
				fmt.Println(100*n + v)
				return
			}
		}
	}
}
