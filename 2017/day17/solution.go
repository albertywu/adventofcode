// Part 1: simulate 2017 insertions in a slice. Part 2: 0 stays at index 0, so only track insertions landing at index 1.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	step, _ := strconv.Atoi(strings.TrimSpace(string(data)))
	buf := []int{0}
	pos := 0
	for v := 1; v <= 2017; v++ {
		pos = (pos+step)%len(buf) + 1
		buf = append(buf, 0)
		copy(buf[pos+1:], buf[pos:])
		buf[pos] = v
	}
	for i, x := range buf {
		if x == 2017 {
			fmt.Println(buf[(i+1)%len(buf)])
		}
	}
	pos = 0
	after0 := 0
	for v := 1; v <= 50000000; v++ {
		pos = (pos+step)%v + 1
		if pos == 1 {
			after0 = v
		}
	}
	fmt.Println(after0)
}
