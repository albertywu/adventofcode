// Five Intcode amps chained; try every phase permutation (0-4 plain chain, 5-9 feedback loop) and keep the max.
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

// thrust runs the amps in a ring until the last one halts and returns its final output.
func thrust(prog []int, phases []int) int {
	amps := make([]*Intcode, len(phases))
	for i, ph := range phases {
		amps[i] = NewIntcode(prog)
		amps[i].inputs = append(amps[i].inputs, ph)
	}
	signal := 0
	for !amps[len(amps)-1].halted {
		for _, a := range amps {
			a.inputs = append(a.inputs, signal)
			a.Run()
			signal = a.output[len(a.output)-1]
			a.output = a.output[:len(a.output)-1]
		}
	}
	return signal
}

// best tries every permutation of lo..lo+4 (Heap-free recursive swap) and returns the max thrust.
func best(prog []int, lo int) int {
	phases := []int{lo, lo + 1, lo + 2, lo + 3, lo + 4}
	result := 0
	var rec func(k int)
	rec = func(k int) {
		if k == len(phases) {
			result = max(result, thrust(prog, phases))
			return
		}
		for i := k; i < len(phases); i++ {
			phases[k], phases[i] = phases[i], phases[k]
			rec(k + 1)
			phases[k], phases[i] = phases[i], phases[k]
		}
	}
	rec(0)
	return result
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
	fmt.Println(best(prog, 0))
	fmt.Println(best(prog, 5))
}
