// Simulate the 50x6 screen (rect / rotate row / rotate column); part 2 reads the lit pixels with a 5x6-cell OCR.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

const W, H = 50, 6

// 6 rows per glyph, '/'-separated; narrower rows are padded to the 5-column cell.
var font = map[string]string{
	"A": ".##./#..#/#..#/####/#..#/#..#", "B": "###./#..#/###./#..#/#..#/###.", "C": ".##./#..#/#.../#.../#..#/.##.",
	"E": "####/#.../###./#.../#.../####", "F": "####/#.../###./#.../#.../#...", "G": ".##./#..#/#.../#.##/#..#/.###",
	"H": "#..#/#..#/####/#..#/#..#/#..#", "I": ".###/..#./..#./..#./..#./.###", "J": "..##/...#/...#/...#/#..#/.##.",
	"K": "#..#/#.#./##../#.#./#.#./#..#", "L": "#.../#.../#.../#.../#.../####", "O": ".##./#..#/#..#/#..#/#..#/.##.",
	"P": "###./#..#/#..#/###./#.../#...", "R": "###./#..#/#..#/###./#.#./#..#", "S": ".###/#.../#.../.##./...#/###.",
	"U": "#..#/#..#/#..#/#..#/#..#/.##.", "Y": "#...#/#...#/.#.#./..#../..#../..#..",
	"Z": "####/...#/..#./.#../#.../####",
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	glyphs := map[string]string{}
	for k, v := range font {
		cell := ""
		for _, r := range strings.Split(v, "/") {
			cell += r + strings.Repeat(".", 5-len(r))
		}
		glyphs[cell] = k
	}
	data, _ := os.ReadFile(path)
	var g [H][W]int
	for _, l := range strings.Split(string(data), "\n") {
		t := strings.Fields(l)
		if len(t) == 0 {
			continue
		}
		switch {
		case t[0] == "rect":
			ab := strings.Split(t[1], "x")
			a, _ := strconv.Atoi(ab[0])
			b, _ := strconv.Atoi(ab[1])
			for y := 0; y < b; y++ {
				for x := 0; x < a; x++ {
					g[y][x] = 1
				}
			}
		case t[1] == "row":
			y, _ := strconv.Atoi(t[2][2:])
			n, _ := strconv.Atoi(t[4])
			row := g[y]
			for x := 0; x < W; x++ {
				g[y][(x+n)%W] = row[x]
			}
		default:
			x, _ := strconv.Atoi(t[2][2:])
			n, _ := strconv.Atoi(t[4])
			var col [H]int
			for y := 0; y < H; y++ {
				col[y] = g[y][x]
			}
			for y := 0; y < H; y++ {
				g[(y+n)%H][x] = col[y]
			}
		}
	}
	lit := 0
	for y := 0; y < H; y++ {
		for x := 0; x < W; x++ {
			lit += g[y][x]
		}
	}
	fmt.Println(lit)
	out := ""
	for c := 0; c < W; c += 5 {
		cell := ""
		for y := 0; y < H; y++ {
			for x := c; x < c+5; x++ {
				if g[y][x] == 1 {
					cell += "#"
				} else {
					cell += "."
				}
			}
		}
		if ch, ok := glyphs[cell]; ok {
			out += ch
		} else {
			out += "?"
		}
	}
	fmt.Println(out)
}
