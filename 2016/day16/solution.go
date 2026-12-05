// Expand with the dragon curve, then checksum: the final checksum bit of each block of 2^k chars (2^k = largest
// power of two dividing the length) is 1 iff the block has an even number of ones.
package main

import (
	"fmt"
	"os"
	"strings"
)

func solve(init string, length int) string {
	a := make([]byte, 0, 2*length+2)
	for i := 0; i < len(init); i++ {
		a = append(a, init[i]-'0')
	}
	for len(a) < length {
		n := len(a)
		a = append(a, 0)
		for i := n - 1; i >= 0; i-- {
			a = append(a, 1-a[i])
		}
	}
	block := length & -length
	var sb strings.Builder
	for i := 0; i < length; i += block {
		ones := 0
		for _, v := range a[i : i+block] {
			ones += int(v)
		}
		if ones%2 == 0 {
			sb.WriteByte('1')
		} else {
			sb.WriteByte('0')
		}
	}
	return sb.String()
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	init := strings.TrimSpace(string(b))
	fmt.Println(solve(init, 272))
	fmt.Println(solve(init, 35651584))
}
