// Run the CPU: x is tracked per cycle. p1 sums cycle*x at cycles 20,60,..; p2 draws a CRT and OCRs the 4x6 letters.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

var font = map[string]string{
	".##.#..##..######..##..#": "A",
	"###.#..####.#..##..####.": "B",
	".##.#..##...#...#..#.##.": "C",
	"#####...###.#...#...####": "E",
	"#####...###.#...#...#...": "F",
	".##.#..##...#.###..#.###": "G",
	"#..##..######..##..##..#": "H",
	".###..#...#...#...#..###": "I",
	"..##...#...#...##..#.##.": "J",
	"#..##.#.##..#.#.#.#.#..#": "K",
	"#...#...#...#...#...####": "L",
	".##.#..##..##..##..#.##.": "O",
	"###.#..##..####.#...#...": "P",
	"###.#..##..####.#.#.#..#": "R",
	".####...#....##....####.": "S",
	"#..##..##..##..##..#.##.": "U",
	"#..##..#.##...#...#...#.": "Y",
	"####...#..#..#..#...####": "Z",
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var xs []int // x during each cycle
	x := 1
	for _, line := range strings.Split(string(data), "\n") {
		if line == "noop" {
			xs = append(xs, x)
		} else if line != "" {
			n, _ := strconv.Atoi(strings.Fields(line)[1])
			xs = append(xs, x, x)
			x += n
		}
	}
	p1 := 0
	for i := 19; i < len(xs); i += 40 {
		p1 += (i + 1) * xs[i]
	}
	fmt.Println(p1)
	var screen [6]string
	for r := 0; r < 6; r++ {
		for c := 0; c < 40; c++ {
			d := c - xs[r*40+c]
			if d >= -1 && d <= 1 {
				screen[r] += "#"
			} else {
				screen[r] += "."
			}
		}
	}
	word := ""
	for c := 0; c < 40; c += 5 {
		key := ""
		for _, row := range screen {
			key += row[c : c+4]
		}
		if l, ok := font[key]; ok {
			word += l
		} else {
			word += "?"
		}
	}
	fmt.Println(word)
}
