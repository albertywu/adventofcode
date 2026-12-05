// Day 17: simulate Tetris-like rocks with row bitmasks; for 10^12 rocks detect a repeat of
// (rock kind, jet index, top 40 rows) and extrapolate the height gained per cycle.
package main

import (
	"fmt"
	"os"
	"strings"
)

var shapes = [][]int{
	{0b0011110},
	{0b0001000, 0b0011100, 0b0001000},
	{0b0011100, 0b0000100, 0b0000100},
	{0b0010000, 0b0010000, 0b0010000, 0b0010000},
	{0b0011000, 0b0011000},
}

var jets string

func heightAfter(n int) int {
	var rows []int
	j, extra, i := 0, 0, 0
	type val struct{ i, h int }
	seen := map[string]val{}
	hit := func(sh []int, y int) bool {
		for k, r := range sh {
			if y+k < len(rows) && rows[y+k]&r != 0 {
				return true
			}
		}
		return false
	}
	shift := func(sh []int, left bool) ([]int, bool) {
		out := make([]int, len(sh))
		for k, r := range sh {
			if left {
				if r&0b1000000 != 0 {
					return nil, false
				}
				out[k] = r << 1
			} else {
				if r&1 != 0 {
					return nil, false
				}
				out[k] = r >> 1
			}
		}
		return out, true
	}
	for i < n {
		shape := append([]int(nil), shapes[i%5]...)
		y := len(rows) + 3
		for {
			push := jets[j]
			j = (j + 1) % len(jets)
			if moved, ok := shift(shape, push == '<'); ok && !hit(moved, y) {
				shape = moved
			}
			if y > 0 && !hit(shape, y-1) {
				y--
			} else {
				break
			}
		}
		for k, r := range shape {
			if y+k < len(rows) {
				rows[y+k] |= r
			} else {
				rows = append(rows, r)
			}
		}
		i++
		key := fmt.Sprint(i%5, j, rows[max(0, len(rows)-40):])
		if v, ok := seen[key]; ok && extra == 0 {
			cycles := (n - i) / (i - v.i)
			extra = cycles * (len(rows) - v.h)
			i += cycles * (i - v.i)
		} else {
			seen[key] = val{i, len(rows)}
		}
	}
	return len(rows) + extra
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	jets = strings.TrimSpace(string(data))
	fmt.Println(heightAfter(2022))
	fmt.Println(heightAfter(1000000000000))
}
