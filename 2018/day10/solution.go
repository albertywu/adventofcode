// Step time until the points' bounding box height is minimal (message converged), then OCR the 6x10 glyphs.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

var glyphs = map[string]string{
	"..##../.#..#./#....#/#....#/#....#/######/#....#/#....#/#....#/#....#": "A",
	"#####./#....#/#....#/#....#/#####./#....#/#....#/#....#/#....#/#####.": "B",
	".####./#....#/#...../#...../#...../#...../#...../#...../#....#/.####.": "C",
	"######/#...../#...../#...../#####./#...../#...../#...../#...../######": "E",
	"######/#...../#...../#...../#####./#...../#...../#...../#...../#.....": "F",
	".####./#....#/#...../#...../#...../#..###/#....#/#....#/#...##/.###.#": "G",
	"#....#/#....#/#....#/#....#/######/#....#/#....#/#....#/#....#/#....#": "H",
	"...###/....#./....#./....#./....#./....#./....#./#...#./#...#./.###..": "J",
	"#....#/#...#./#..#../#.#.../##..../##..../#.#.../#..#../#...#./#....#": "K",
	"#...../#...../#...../#...../#...../#...../#...../#...../#...../######": "L",
	"#....#/##...#/##...#/#.#..#/#.#..#/#..#.#/#..#.#/#...##/#...##/#....#": "N",
	"#####./#....#/#....#/#....#/#####./#...../#...../#...../#...../#.....": "P",
	"#####./#....#/#....#/#....#/#####./#..#../#...#./#...#./#....#/#....#": "R",
	"#....#/#....#/.#..#./.#..#./..##../..##../.#..#./.#..#./#....#/#....#": "X",
	"######/.....#/.....#/....#./...#../..#.../.#..../#...../#...../######": "Z",
}

type pt struct{ x, y, vx, vy int }

var pts []pt

func height(t int) int {
	lo, hi := 1<<60, -(1 << 60)
	for _, p := range pts {
		y := p.y + p.vy*t
		lo, hi = min(lo, y), max(hi, y)
	}
	return hi - lo
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	for _, l := range strings.Split(string(data), "\n") {
		m := re.FindAllString(l, -1)
		if len(m) == 4 {
			var v [4]int
			for i := range v {
				v[i], _ = strconv.Atoi(m[i])
			}
			pts = append(pts, pt{v[0], v[1], v[2], v[3]})
		}
	}
	t := 0
	for height(t+1) < height(t) {
		t++
	}
	cells := map[[2]int]bool{}
	minx, maxx, miny := 1<<60, -(1 << 60), 1<<60
	for _, p := range pts {
		x, y := p.x+p.vx*t, p.y+p.vy*t
		cells[[2]int{x, y}] = true
		minx, maxx, miny = min(minx, x), max(maxx, x), min(miny, y)
	}
	width := maxx - minx + 1
	text := ""
	for i := 0; i < (width+2)/8; i++ {
		var rows []string
		for r := 0; r < 10; r++ {
			row := ""
			for c := 0; c < 6; c++ {
				if cells[[2]int{minx + 8*i + c, miny + r}] {
					row += "#"
				} else {
					row += "."
				}
			}
			rows = append(rows, row)
		}
		if g, ok := glyphs[strings.Join(rows, "/")]; ok {
			text += g
		} else {
			text += "?"
		}
	}
	fmt.Println(text)
	fmt.Println(t)
}
