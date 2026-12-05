// Build the 128x128 grid from knot hashes (rows keyed "key-N"), count set bits, then count 4-connected regions by flood fill.
package main

import (
	"fmt"
	"os"
	"strings"
)

func knotHash(s string) [16]int {
	lengths := []int{}
	for _, c := range []byte(s) {
		lengths = append(lengths, int(c))
	}
	lengths = append(lengths, 17, 31, 73, 47, 23)
	var lst [256]int
	for i := range lst {
		lst[i] = i
	}
	pos, skip := 0, 0
	for round := 0; round < 64; round++ {
		for _, ln := range lengths {
			for i := 0; i < ln/2; i++ {
				a, b := (pos+i)%256, (pos+ln-1-i)%256
				lst[a], lst[b] = lst[b], lst[a]
			}
			pos = (pos + ln + skip) % 256
			skip++
		}
	}
	var out [16]int
	for i := range lst {
		out[i/16] ^= lst[i]
	}
	return out
}

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	key := strings.TrimSpace(string(data))
	var grid [128][128]bool
	p1 := 0
	for r := 0; r < 128; r++ {
		h := knotHash(fmt.Sprintf("%s-%d", key, r))
		for i, b := range h {
			for k := 0; k < 8; k++ {
				if (b>>(7-k))&1 == 1 {
					grid[r][i*8+k] = true
					p1++
				}
			}
		}
	}
	regions := 0
	for r := 0; r < 128; r++ {
		for c := 0; c < 128; c++ {
			if !grid[r][c] {
				continue
			}
			regions++
			grid[r][c] = false
			stack := [][2]int{{r, c}}
			for len(stack) > 0 {
				p := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
					ny, nx := p[0]+d[0], p[1]+d[1]
					if ny >= 0 && ny < 128 && nx >= 0 && nx < 128 && grid[ny][nx] {
						grid[ny][nx] = false
						stack = append(stack, [2]int{ny, nx})
					}
				}
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(regions)
}
