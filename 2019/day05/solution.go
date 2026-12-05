// Intcode (opcodes 1-9, parameter modes): run with input 1 for part 1 and 5 for part 2; answer is the last output.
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

func diagnostic(prog []int, id int) int {
	c := NewIntcode(prog)
	c.inputs = append(c.inputs, id)
	c.Run()
	for _, v := range c.output[:len(c.output)-1] {
		if v != 0 {
			panic(fmt.Sprint("test failed ", c.output))
		}
	}
	return c.output[len(c.output)-1]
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
	fmt.Println(diagnostic(prog, 1))
	fmt.Println(diagnostic(prog, 5))
}
