// Day 23: 50 Intcode NICs stepped round-robin (-1 when a NIC has no input). Packets to 255 go to the NAT;
// when a whole round has no traffic the network is idle and the NAT resends its last packet to address 0.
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
	nics := make([]*VM, 50)
	for i := range nics {
		nics[i] = NewVM(prog)
		nics[i].inp = []int64{int64(i)}
	}
	var natX, natY, lastSent int64
	haveNat, haveFirst, haveLast := false, false, false
	for {
		active := false
		for _, n := range nics {
			hadInput := len(n.inp) > 0
			if !hadInput {
				n.inp = append(n.inp, -1)
			}
			n.Run()
			if hadInput || len(n.out) > 0 {
				active = true
			}
			for j := 0; j+2 < len(n.out); j += 3 {
				dest, x, y := n.out[j], n.out[j+1], n.out[j+2]
				if dest == 255 {
					natX, natY, haveNat = x, y, true
					if !haveFirst {
						haveFirst = true
						fmt.Println(y)
					}
				} else {
					nics[dest].inp = append(nics[dest].inp, x, y)
				}
			}
			n.out = nil
		}
		if !active && haveNat {
			if haveLast && natY == lastSent {
				fmt.Println(natY)
				return
			}
			lastSent, haveLast = natY, true
			nics[0].inp = append(nics[0].inp, natX, natY)
		}
	}
}
