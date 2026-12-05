// Day 15: BFS over the maze, cloning the Intcode VM per frontier cell; part 2 floods from the oxygen system.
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

type pt [2]int

var dirs = []struct {
	cmd    int64
	dx, dy int
}{{1, 0, -1}, {2, 0, 1}, {3, -1, 0}, {4, 1, 0}}

type item struct {
	p  pt
	vm *VM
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
	dist := map[pt]int{{0, 0}: 0}
	open := map[pt]bool{{0, 0}: true}
	var oxygen pt
	queue := []item{{pt{0, 0}, NewVM(prog)}}
	for h := 0; h < len(queue); h++ {
		it := queue[h]
		for _, d := range dirs {
			np := pt{it.p[0] + d.dx, it.p[1] + d.dy}
			if _, ok := dist[np]; ok {
				continue
			}
			v := it.vm.Clone()
			v.inp = append(v.inp, d.cmd)
			v.out = nil
			v.Run()
			r := v.out[0]
			if r == 0 {
				dist[np] = -1
				continue
			}
			dist[np] = dist[it.p] + 1
			open[np] = true
			if r == 2 {
				oxygen = np
			}
			queue = append(queue, item{np, v})
		}
	}
	fmt.Println(dist[oxygen])

	seen := map[pt]int{oxygen: 0}
	q := []pt{oxygen}
	best := 0
	for h := 0; h < len(q); h++ {
		p := q[h]
		if seen[p] > best {
			best = seen[p]
		}
		for _, d := range dirs {
			n := pt{p[0] + d.dx, p[1] + d.dy}
			if _, ok := seen[n]; !ok && open[n] {
				seen[n] = seen[p] + 1
				q = append(q, n)
			}
		}
	}
	fmt.Println(best)
}
