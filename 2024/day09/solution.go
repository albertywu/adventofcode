// Day 9: part 1 compacts block by block with two pointers; part 2 moves whole files (highest id first) into the leftmost fitting gap.
package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	p := "input.txt"
	if len(os.Args) > 1 {
		p = os.Args[1]
	}
	data, _ := os.ReadFile(p)
	s := strings.TrimSpace(string(data))
	var blocks []int
	var files, gaps [][2]int
	for i := 0; i < len(s); i++ {
		n := int(s[i] - '0')
		v := -1
		if i%2 == 0 {
			files = append(files, [2]int{len(blocks), n})
			v = i / 2
		} else {
			gaps = append(gaps, [2]int{len(blocks), n})
		}
		for k := 0; k < n; k++ {
			blocks = append(blocks, v)
		}
	}
	b := append([]int{}, blocks...)
	i, j := 0, len(b)-1
	for {
		for i < j && b[i] != -1 {
			i++
		}
		for i < j && b[j] == -1 {
			j--
		}
		if i >= j {
			break
		}
		b[i], b[j] = b[j], -1
	}
	p1 := 0
	for k, v := range b {
		if v >= 0 {
			p1 += k * v
		}
	}
	fmt.Println(p1)
	p2 := 0
	for fid := len(files) - 1; fid >= 0; fid-- {
		pos, n := files[fid][0], files[fid][1]
		for g := range gaps {
			if gaps[g][0] >= pos {
				break
			}
			if gaps[g][1] >= n {
				pos = gaps[g][0]
				gaps[g][0] += n
				gaps[g][1] -= n
				break
			}
		}
		p2 += fid * (pos*n + n*(n-1)/2)
	}
	fmt.Println(p2)
}
