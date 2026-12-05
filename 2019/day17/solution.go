// Day 17: read the camera view for intersections; trace the scaffold path as L/R/n tokens, split it into
// main + A/B/C routines (<= 20 chars each) by DFS, and feed them to the robot (memory[0] = 2).
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Intcode VM: Run executes until halt or until input is needed.
type VM struct {
	m      []int64
	ip, rb int64
	inp    []int64
	out    []int64
	halted bool
}

func NewVM(prog []int64) *VM {
	return &VM{m: append([]int64(nil), prog...)}
}

func (v *VM) Clone() *VM {
	return &VM{m: append([]int64(nil), v.m...), ip: v.ip, rb: v.rb,
		inp: append([]int64(nil), v.inp...), out: append([]int64(nil), v.out...), halted: v.halted}
}

func (v *VM) rd(a int64) int64 {
	if a < int64(len(v.m)) {
		return v.m[a]
	}
	return 0
}

func (v *VM) wr(a, x int64) {
	for a >= int64(len(v.m)) {
		v.m = append(v.m, make([]int64, len(v.m)+16)...)
	}
	v.m[a] = x
}

func (v *VM) addr(i int64) int64 {
	mode := v.rd(v.ip) / pow10(i+1) % 10
	x := v.rd(v.ip + i)
	switch mode {
	case 0:
		return x
	case 1:
		return v.ip + i
	}
	return v.rb + x
}

func pow10(n int64) int64 {
	r := int64(1)
	for ; n > 0; n-- {
		r *= 10
	}
	return r
}

func b2i(b bool) int64 {
	if b {
		return 1
	}
	return 0
}

func (v *VM) Run() {
	for {
		op := v.rd(v.ip) % 100
		switch op {
		case 99:
			v.halted = true
			return
		case 1:
			v.wr(v.addr(3), v.rd(v.addr(1))+v.rd(v.addr(2)))
			v.ip += 4
		case 2:
			v.wr(v.addr(3), v.rd(v.addr(1))*v.rd(v.addr(2)))
			v.ip += 4
		case 3:
			if len(v.inp) == 0 {
				return
			}
			v.wr(v.addr(1), v.inp[0])
			v.inp = v.inp[1:]
			v.ip += 2
		case 4:
			v.out = append(v.out, v.rd(v.addr(1)))
			v.ip += 2
		case 5:
			if v.rd(v.addr(1)) != 0 {
				v.ip = v.rd(v.addr(2))
			} else {
				v.ip += 3
			}
		case 6:
			if v.rd(v.addr(1)) == 0 {
				v.ip = v.rd(v.addr(2))
			} else {
				v.ip += 3
			}
		case 7:
			v.wr(v.addr(3), b2i(v.rd(v.addr(1)) < v.rd(v.addr(2))))
			v.ip += 4
		case 8:
			v.wr(v.addr(3), b2i(v.rd(v.addr(1)) == v.rd(v.addr(2))))
			v.ip += 4
		case 9:
			v.rb += v.rd(v.addr(1))
			v.ip += 2
		default:
			panic(fmt.Sprintf("bad opcode %d at %d", op, v.ip))
		}
	}
}

var grid []string
var tokens []string

func at(x, y int) byte {
	if y >= 0 && y < len(grid) && x >= 0 && x < len(grid[y]) {
		return grid[y][x]
	}
	return '.'
}

func equalAt(i int, f []string) bool {
	if i+len(f) > len(tokens) {
		return false
	}
	for j, t := range f {
		if tokens[i+j] != t {
			return false
		}
	}
	return true
}

func compress(i int, funcs [][]string, seq string) (string, [][]string, bool) {
	if i == len(tokens) {
		return seq, funcs, true
	}
	if len(seq) >= 10 {
		return "", nil, false
	}
	for k, f := range funcs {
		if equalAt(i, f) {
			if s, fs, ok := compress(i+len(f), funcs, seq+string("ABC"[k])); ok {
				return s, fs, true
			}
		}
	}
	if len(funcs) < 3 {
		for n := 1; i+n <= len(tokens); n++ {
			f := tokens[i : i+n]
			if len(strings.Join(f, ",")) > 20 {
				break
			}
			nf := append(append([][]string{}, funcs...), f)
			if s, fs, ok := compress(i+n, nf, seq+string("ABC"[len(funcs)])); ok {
				return s, fs, true
			}
		}
	}
	return "", nil, false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var prog []int64
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		n, _ := strconv.ParseInt(s, 10, 64)
		prog = append(prog, n)
	}
	vm := NewVM(prog)
	vm.Run()
	var sb strings.Builder
	for _, c := range vm.out {
		sb.WriteByte(byte(c))
	}
	grid = strings.Split(strings.TrimSpace(sb.String()), "\n")

	sum := 0
	x, y, dx, dy := 0, 0, 0, 0
	for j := range grid {
		for i := range grid[j] {
			if at(i, j) == '#' && at(i+1, j) == '#' && at(i-1, j) == '#' && at(i, j+1) == '#' && at(i, j-1) == '#' {
				sum += i * j
			}
			switch grid[j][i] {
			case '^':
				x, y, dx, dy = i, j, 0, -1
			case 'v':
				x, y, dx, dy = i, j, 0, 1
			case '<':
				x, y, dx, dy = i, j, -1, 0
			case '>':
				x, y, dx, dy = i, j, 1, 0
			}
		}
	}
	fmt.Println(sum)

	for {
		var turn string
		var ndx, ndy int
		if at(x+dy, y-dx) == '#' {
			turn, ndx, ndy = "L", dy, -dx
		} else if at(x-dy, y+dx) == '#' {
			turn, ndx, ndy = "R", -dy, dx
		} else {
			break
		}
		dx, dy = ndx, ndy
		n := 0
		for at(x+dx, y+dy) == '#' {
			x += dx
			y += dy
			n++
		}
		tokens = append(tokens, turn, strconv.Itoa(n))
	}

	seq, funcs, _ := compress(0, nil, "")
	lines := []string{strings.Join(strings.Split(seq, ""), ",")}
	for _, f := range funcs {
		lines = append(lines, strings.Join(f, ","))
	}
	lines = append(lines, "n")
	vm = NewVM(prog)
	vm.m[0] = 2
	for _, c := range strings.Join(lines, "\n") + "\n" {
		vm.inp = append(vm.inp, int64(c))
	}
	vm.Run()
	fmt.Println(vm.out[len(vm.out)-1])
}
