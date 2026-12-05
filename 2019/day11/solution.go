// Intcode hull-painting robot: part 1 counts painted panels from a black start, part 2 starts on white and OCRs the painted panels.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Intcode computer: Run executes until halt or until it needs input that is not queued.
type Intcode struct {
	mem    []int
	ip     int
	rel    int
	inputs []int
	output []int
	halted bool
}

func NewIntcode(prog []int) *Intcode {
	return &Intcode{mem: append([]int(nil), prog...)}
}

// addr returns the address of the n-th parameter (1-based) of the current instruction.
func (c *Intcode) addr(n int) int {
	mode := c.mem[c.ip] / pow10(n+1) % 10
	a := c.ip + n
	switch mode {
	case 0:
		a = c.mem[a]
	case 2:
		a = c.mem[a] + c.rel
	}
	for a >= len(c.mem) {
		c.mem = append(c.mem, make([]int, len(c.mem)+1)...)
	}
	return a
}

func pow10(n int) int {
	r := 1
	for ; n > 0; n-- {
		r *= 10
	}
	return r
}

func b2i(b bool) int {
	if b {
		return 1
	}
	return 0
}

func (c *Intcode) Run() {
	for {
		op := c.mem[c.ip] % 100
		switch op {
		case 99:
			c.halted = true
			return
		case 1, 2, 7, 8:
			a, b, d := c.addr(1), c.addr(2), c.addr(3)
			x, y := c.mem[a], c.mem[b]
			switch op {
			case 1:
				c.mem[d] = x + y
			case 2:
				c.mem[d] = x * y
			case 7:
				c.mem[d] = b2i(x < y)
			case 8:
				c.mem[d] = b2i(x == y)
			}
			c.ip += 4
		case 3:
			if len(c.inputs) == 0 {
				return
			}
			c.mem[c.addr(1)] = c.inputs[0]
			c.inputs = c.inputs[1:]
			c.ip += 2
		case 4:
			c.output = append(c.output, c.mem[c.addr(1)])
			c.ip += 2
		case 5, 6:
			a, b := c.addr(1), c.addr(2)
			if (c.mem[a] != 0) == (op == 5) {
				c.ip = c.mem[b]
			} else {
				c.ip += 3
			}
		case 9:
			c.rel += c.mem[c.addr(1)]
			c.ip += 2
		default:
			panic(fmt.Sprintf("bad opcode %d at %d", op, c.ip))
		}
	}
}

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

type pt struct{ x, y int }

// paint runs the robot and returns the color of every panel it painted.
func paint(prog []int, startColor int) map[pt]int {
	cpu := NewIntcode(prog)
	panels := map[pt]int{}
	p, dx, dy, color := pt{}, 0, -1, startColor
	for {
		cpu.inputs = append(cpu.inputs, color)
		cpu.Run()
		if len(cpu.output) == 0 {
			return panels
		}
		paintColor, turn := cpu.output[0], cpu.output[1]
		cpu.output = cpu.output[:0]
		panels[p] = paintColor
		if turn == 0 { // turn left / right (y grows downward)
			dx, dy = dy, -dx
		} else {
			dx, dy = -dy, dx
		}
		p = pt{p.x + dx, p.y + dy}
		color = panels[p]
		if cpu.halted {
			return panels
		}
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog []int
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		v, _ := strconv.Atoi(s)
		prog = append(prog, v)
	}
	fmt.Println(len(paint(prog, 0)))
	panels := paint(prog, 1)
	x0, x1, y0, y1 := 1<<30, -1<<30, 1<<30, -1<<30
	for p, c := range panels {
		if c == 1 {
			x0, x1, y0, y1 = min(x0, p.x), max(x1, p.x), min(y0, p.y), max(y1, p.y)
		}
	}
	width := (x1 - x0 + 5) / 5 * 5
	var rows []string
	for y := y0; y <= y1; y++ {
		row := ""
		for x := x0; x < x0+width; x++ {
			if panels[pt{x, y}] == 1 {
				row += "#"
			} else {
				row += "."
			}
		}
		rows = append(rows, row)
	}
	fmt.Println(ocr(rows))
}
