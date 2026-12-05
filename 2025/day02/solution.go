// Brute force every ID in each range; check if the string is a block repeated twice (p1) or 2+ times (p2).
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
	var p1, p2 int64
	for _, r := range strings.Split(strings.TrimSpace(string(data)), ",") {
		ab := strings.Split(r, "-")
		a, _ := strconv.ParseInt(ab[0], 10, 64)
		b, _ := strconv.ParseInt(ab[1], 10, 64)
		for n := a; n <= b; n++ {
			s := strconv.FormatInt(n, 10)
			L := len(s)
			if L%2 == 0 && s[:L/2] == s[L/2:] {
				p1 += n
			}
			for k := 1; k <= L/2; k++ {
				if L%k == 0 && strings.Repeat(s[:k], L/k) == s {
					p2 += n
					break
				}
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
