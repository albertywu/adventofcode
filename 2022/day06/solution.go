// First position where the last N characters are all distinct (N=4 then 14); answer is the 1-based end index.
package main

import (
	"fmt"
	"os"
	"strings"
)

func find(s string, n int) int {
	for i := n; i <= len(s); i++ {
		seen := map[byte]bool{}
		for j := i - n; j < i; j++ {
			seen[s[j]] = true
		}
		if len(seen) == n {
			return i
		}
	}
	return -1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	s := strings.TrimSpace(string(data))
	fmt.Println(find(s, 4))
	fmt.Println(find(s, 14))
}
