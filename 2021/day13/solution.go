// Fold the dot set (reflect coordinates past each fold line); part 1 = dots after first fold,
// part 2 = OCR the final 4x6 letter art.
package main

import (
	"fmt"
	"os"
	"strings"
)

const letters = "ABCEFGHIJKLOPRSUZ"

var glyphs = []string{
	".##.#..##..######..##..#",
	"###.#..####.#..##..####.",
	".##.#..##...#...#..#.##.",
	"#####...###.#...#...####",
	"#####...###.#...#...#...",
	".##.#..##...#.###..#.###",
	"#..##..######..##..##..#",
	".###..#...#...#...#..###",
	"..##...#...#...##..#.##.",
	"#..##.#.##..#.#.#.#.#..#",
	"#...#...#...#...#...####",
	".##.#..##..##..##..#.##.",
	"###.#..##..####.#...#...",
	"###.#..##..####.#.#.#..#",
	".####...#....##....####.",
	"#..##..##..##..##..#.##.",
	"####...#..#..#..#...####",
}

var font = func() map[string]string {
	m := map[string]string{}
	for i, g := range glyphs {
		m[g] = string(letters[i])
	}
	return m
}()

type pt struct{ x, y int }

func ocr(dots map[pt]bool, width int) string {
	out := ""
	for i := 0; i < (width+1)/5; i++ {
		key := ""
		for y := 0; y < 6; y++ {
			for x := 0; x < 4; x++ {
				if dots[pt{5*i + x, y}] {
					key += "#"
				} else {
					key += "."
				}
			}
		}
		if c, ok := font[key]; ok {
			out += c
		} else {
			out += "?"
		}
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	parts := strings.Split(string(data), "\n\n")
	dots := map[pt]bool{}
	for _, l := range strings.Fields(parts[0]) {
		var p pt
		fmt.Sscanf(l, "%d,%d", &p.x, &p.y)
		dots[p] = true
	}
	part1, width := 0, 0
	for n, line := range strings.Split(strings.TrimSpace(parts[1]), "\n") {
		var v int
		fmt.Sscanf(line[strings.Index(line, "=")+1:], "%d", &v)
		axisX := strings.Contains(line, "x=")
		next := map[pt]bool{}
		for p := range dots {
			if axisX && p.x > v {
				p.x = 2*v - p.x
			}
			if !axisX && p.y > v {
				p.y = 2*v - p.y
			}
			next[p] = true
		}
		if axisX {
			width = v
		}
		dots = next
		if n == 0 {
			part1 = len(dots)
		}
	}
	fmt.Println(part1)
	fmt.Println(ocr(dots, width))
}
