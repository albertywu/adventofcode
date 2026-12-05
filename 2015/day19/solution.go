// Part 1: apply every rule at every match, count distinct results.
// Part 2: the grammar is binary-ish except Rn/Ar (parens) and Y (comma): steps = tokens - #Rn - #Ar - 2*#Y - 1.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.SplitN(strings.TrimSpace(string(data)), "\n\n", 2)
	mol := strings.TrimSpace(parts[1])
	out := map[string]bool{}
	for _, l := range strings.Split(parts[0], "\n") {
		r := strings.Split(l, " => ")
		a, b := r[0], r[1]
		for i := 0; i+len(a) <= len(mol); i++ {
			if mol[i:i+len(a)] == a {
				out[mol[:i]+b+mol[i+len(a):]] = true
			}
		}
	}
	fmt.Println(len(out))
	tokens := regexp.MustCompile(`[A-Z][a-z]?`).FindAllString(mol, -1)
	special := 0
	for _, t := range tokens {
		switch t {
		case "Rn", "Ar":
			special++
		case "Y":
			special += 2
		}
	}
	fmt.Println(len(tokens) - special - 1)
}
