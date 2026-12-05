// Part 1: run one program until the first non-zero rcv. Part 2: run two programs (p = 0/1) with message queues until both block.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type Ins struct{ op, x, y string }

var prog []Ins

type Prog struct {
	reg  map[string]int64
	pc   int
	q    []int64
	sent int
}

func newProg(pid int64) *Prog { return &Prog{reg: map[string]int64{"p": pid}} }

func (p *Prog) val(s string) int64 {
	if s[0] >= 'a' && s[0] <= 'z' {
		return p.reg[s]
	}
	v, _ := strconv.ParseInt(s, 10, 64)
	return v
}

// run executes until blocked/terminated; in part-1 mode returns (frequency, true) on the first non-zero rcv.
func (p *Prog) run(out *[]int64, part1 bool) (int64, bool) {
	var last int64
	for p.pc >= 0 && p.pc < len(prog) {
		in := prog[p.pc]
		switch in.op {
		case "snd":
			last = p.val(in.x)
			*out = append(*out, last)
			p.sent++
		case "set":
			p.reg[in.x] = p.val(in.y)
		case "add":
			p.reg[in.x] = p.val(in.x) + p.val(in.y)
		case "mul":
			p.reg[in.x] = p.val(in.x) * p.val(in.y)
		case "mod":
			p.reg[in.x] = p.val(in.x) % p.val(in.y)
		case "rcv":
			if part1 {
				if p.val(in.x) != 0 {
					return last, true
				}
			} else if len(p.q) > 0 {
				p.reg[in.x] = p.q[0]
				p.q = p.q[1:]
			} else {
				return 0, false
			}
		case "jgz":
			if p.val(in.x) > 0 {
				p.pc += int(p.val(in.y))
				continue
			}
		}
		p.pc++
	}
	return 0, false
}

func main() {
	file := "input.txt"
	if len(os.Args) > 1 {
		file = os.Args[1]
	}
	data, _ := os.ReadFile(file)
	for _, l := range strings.Split(string(data), "\n") {
		f := strings.Fields(l)
		if len(f) == 0 {
			continue
		}
		in := Ins{op: f[0], x: f[1]}
		if len(f) > 2 {
			in.y = f[2]
		}
		prog = append(prog, in)
	}
	var sink []int64
	if v, ok := newProg(0).run(&sink, true); ok {
		fmt.Println(v)
	} else {
		fmt.Println("None")
	}
	p0, p1 := newProg(0), newProg(1)
	for {
		n0, n1 := p0.sent, p1.sent
		p0.run(&p1.q, false)
		p1.run(&p0.q, false)
		if p0.sent == n0 && p1.sent == n1 {
			break
		}
	}
	fmt.Println(p1.sent)
}
