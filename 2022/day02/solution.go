// Rock-paper-scissors as 0/1/2: outcome = (b-a+1)%3; part 2 reads the second column as the outcome instead.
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
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if len(line) < 3 {
			continue
		}
		a, b := int(line[0])-65, int(line[2])-88
		p1 += b + 1 + 3*((b-a+4)%3)
		p2 += (a+b+2)%3 + 1 + 3*b
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
