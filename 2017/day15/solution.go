// Two LCG generators (mod 2^31-1); part 2 filters A to multiples of 4 and B to multiples of 8.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
)

const M = 2147483647

func judge(a, b uint64, pairs int, ma, mb uint64) int {
	count := 0
	for i := 0; i < pairs; i++ {
		for a = a * 16807 % M; a&ma != 0; a = a * 16807 % M {
		}
		for b = b * 48271 % M; b&mb != 0; b = b * 48271 % M {
		}
		if a&0xFFFF == b&0xFFFF {
			count++
		}
	}
	return count
}

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	m := regexp.MustCompile(`\d+`).FindAllString(string(data), -1)
	a0, _ := strconv.ParseUint(m[0], 10, 64)
	b0, _ := strconv.ParseUint(m[1], 10, 64)
	fmt.Println(judge(a0, b0, 40000000, 0, 0))
	fmt.Println(judge(a0, b0, 5000000, 3, 7))
}
