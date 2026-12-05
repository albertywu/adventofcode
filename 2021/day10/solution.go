// Stack-match brackets. A mismatched closer scores for part 1; lines that just run out leave a stack whose
// completion string is scored base-5 for part 2 (answer = median).
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	pairs := map[rune]rune{'(': ')', '[': ']', '{': '}', '<': '>'}
	errScore := map[rune]int{')': 3, ']': 57, '}': 1197, '>': 25137}
	fix := map[rune]int{')': 1, ']': 2, '}': 3, '>': 4}
	p1 := 0
	var scores []int
	for _, line := range strings.Fields(string(data)) {
		var stack []rune
		corrupt := false
		for _, ch := range line {
			if c, ok := pairs[ch]; ok {
				stack = append(stack, c)
				continue
			}
			top := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			if top != ch {
				p1 += errScore[ch]
				corrupt = true
				break
			}
		}
		if !corrupt {
			s := 0
			for i := len(stack) - 1; i >= 0; i-- {
				s = s*5 + fix[stack[i]]
			}
			scores = append(scores, s)
		}
	}
	sort.Ints(scores)
	fmt.Println(p1)
	fmt.Println(scores[len(scores)/2])
}
