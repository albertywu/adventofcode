// Split into 25x6 layers; part 1 checks the layer with fewest zeros, part 2 stacks layers (first non-2 pixel) and OCRs.
package main

import (
	"fmt"
	"os"
	"strings"
)

const W, H = 25, 6

var font = map[string]string{
	".##.#..##..######..##..#": "A", "###.#..####.#..##..####.": "B",
	".##.#..##...#...#..#.##.": "C", "#####...###.#...#...####": "E",
	"#####...###.#...#...#...": "F", ".##.#..##...#.###..#.###": "G",
	"#..##..######..##..##..#": "H", ".###..#...#...#...#..###": "I",
	"..##...#...#...##..#.##.": "J", "#..##.#.##..#.#.#.#.#..#": "K",
	"#...#...#...#...#...####": "L", ".##.#..##..##..##..#.##.": "O",
	"###.#..##..####.#...#...": "P", "###.#..##..####.#.#.#..#": "R",
	".####...#....##....####.": "S", "#..##..##..##..##..#.##.": "U",
	"#..##..#.#.#..#...#...#.": "Y", "####...#..#..#..#...####": "Z",
}

// ocr reads 4x6 glyphs spaced 5 columns apart; '?' for unknown shapes.
func ocr(rows []string) string {
	out := ""
	for x := 0; x+4 <= len(rows[0]); x += 5 {
		key := ""
		for _, r := range rows {
			key += r[x : x+4]
		}
		if ch, ok := font[key]; ok {
			out += ch
		} else {
			out += "?"
		}
	}
	return out
}

func count(s string, ch byte) int { return strings.Count(s, string(ch)) }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	raw, _ := os.ReadFile(path)
	data := strings.TrimSpace(string(raw))
	n := W * H
	var layers []string
	for i := 0; i+n <= len(data); i += n {
		layers = append(layers, data[i:i+n])
	}
	best := layers[0]
	for _, l := range layers {
		if count(l, '0') < count(best, '0') {
			best = l
		}
	}
	fmt.Println(count(best, '1') * count(best, '2'))
	rows := make([]string, H)
	for i := 0; i < n; i++ {
		for _, l := range layers {
			if l[i] != '2' {
				ch := "."
				if l[i] == '1' {
					ch = "#"
				}
				rows[i/W] += ch
				break
			}
		}
	}
	fmt.Println(ocr(rows))
}
