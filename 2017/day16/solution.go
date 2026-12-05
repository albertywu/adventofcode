// Run the dance once for part 1; for part 2 find the cycle length of the repeated dance and use 10^9 mod cycle.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var moves []string
var n = 16

func dance(s string) string {
	p := []byte(s)
	for _, m := range moves {
		switch m[0] {
		case 's':
			k, _ := strconv.Atoi(m[1:])
			k %= n
			q := append(append([]byte{}, p[n-k:]...), p[:n-k]...)
			p = q
		case 'x':
			var a, b int
			fmt.Sscanf(m[1:], "%d/%d", &a, &b)
			p[a], p[b] = p[b], p[a]
		case 'p':
			a, b := m[1], m[3]
			i := strings.IndexByte(string(p), a)
			j := strings.IndexByte(string(p), b)
			p[i], p[j] = p[j], p[i]
		}
	}
	return string(p)
}

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	if len(os.Args) > 2 {
		n, _ = strconv.Atoi(os.Args[2])
	}
	data, _ := os.ReadFile(file)
	moves = strings.Split(strings.TrimSpace(string(data)), ",")
	start := "abcdefghijklmnop"[:n]
	seen := []string{start}
	s := start
	for {
		s = dance(s)
		if s == start {
			break
		}
		seen = append(seen, s)
	}
	fmt.Println(dance(start))
	fmt.Println(seen[1000000000%len(seen)])
}
