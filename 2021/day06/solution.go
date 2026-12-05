// Keep a histogram of fish by timer (0..8); each day timer-0 fish reset to 6 and spawn an equal number of 8s.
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
	var t [9]int64
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		n, _ := strconv.Atoi(s)
		t[n]++
	}
	after := func(days int) int64 {
		c := t
		for d := 0; d < days; d++ {
			z := c[0]
			copy(c[:], c[1:])
			c[8] = z
			c[6] += z
		}
		var sum int64
		for _, v := range c {
			sum += v
		}
		return sum
	}
	fmt.Println(after(80))
	fmt.Println(after(256))
}
