// Row-by-row beam simulation with timeline counts per column: splits counted for p1, total timelines for p2.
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
	rows := strings.Fields(string(data))
	W := len(rows[0])
	beams := make([]int64, W)
	beams[strings.IndexByte(rows[0], 'S')] = 1
	splits := 0
	for _, row := range rows[1:] {
		nxt := make([]int64, W)
		for x, c := range beams {
			if c == 0 {
				continue
			}
			if row[x] == '^' {
				splits++
				if x > 0 {
					nxt[x-1] += c
				}
				if x < W-1 {
					nxt[x+1] += c
				}
			} else {
				nxt[x] += c
			}
		}
		beams = nxt
	}
	var total int64
	for _, c := range beams {
		total += c
	}
	fmt.Println(splits)
	fmt.Println(total)
}
