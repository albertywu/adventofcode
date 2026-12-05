// Day 19: probe the tractor beam with a fresh VM per point. Part 2 walks down the beam's left edge and checks
// whether the square's top-right corner (x+99, y-99) is also inside the beam.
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

var prog []int64

func pulled(x, y int) bool {
	vm := NewVM(prog)
	vm.inp = []int64{int64(x), int64(y)}
	vm.Run()
	return vm.out[0] == 1
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	for _, s := range strings.Split(strings.TrimSpace(string(data)), ",") {
		n, _ := strconv.ParseInt(s, 10, 64)
		prog = append(prog, n)
	}
	count := 0
	for y := 0; y < 50; y++ {
		for x := 0; x < 50; x++ {
			if pulled(x, y) {
				count++
			}
		}
	}
	fmt.Println(count)

	x, y := 0, 100
	for {
		for !pulled(x, y) {
			x++
		}
		if pulled(x+99, y-99) {
			fmt.Println(x*10000 + y - 99)
			return
		}
		y++
	}
}
