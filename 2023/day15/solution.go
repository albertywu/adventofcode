// Day 15: HASH algorithm; part 2 simulates 256 boxes of lenses (ordered slices) and sums focusing power.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type lens struct {
	label string
	f     int
}

func hash(s string) int {
	v := 0
	for i := 0; i < len(s); i++ {
		v = (v + int(s[i])) * 17 % 256
	}
	return v
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	steps := strings.Split(strings.TrimSpace(string(data)), ",")
	p1 := 0
	var boxes [256][]lens
	for _, s := range steps {
		p1 += hash(s)
		if strings.HasSuffix(s, "-") {
			label := s[:len(s)-1]
			b := hash(label)
			for i, l := range boxes[b] {
				if l.label == label {
					boxes[b] = append(boxes[b][:i], boxes[b][i+1:]...)
					break
				}
			}
		} else {
			parts := strings.Split(s, "=")
			f, _ := strconv.Atoi(parts[1])
			b := hash(parts[0])
			found := false
			for i := range boxes[b] {
				if boxes[b][i].label == parts[0] {
					boxes[b][i].f = f
					found = true
				}
			}
			if !found {
				boxes[b] = append(boxes[b], lens{parts[0], f})
			}
		}
	}
	p2 := 0
	for b, box := range boxes {
		for i, l := range box {
			p2 += (b + 1) * (i + 1) * l.f
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
