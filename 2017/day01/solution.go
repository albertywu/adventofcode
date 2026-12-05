// Sum digits equal to the digit `step` ahead (circular): step 1 for part 1, len/2 for part 2.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(b))
	n := len(s)
	solve := func(step int) int {
		t := 0
		for i := 0; i < n; i++ {
			if s[i] == s[(i+step)%n] {
				t += int(s[i] - '0')
			}
		}
		return t
	}
	fmt.Println(solve(1))
	fmt.Println(solve(n / 2))
}
