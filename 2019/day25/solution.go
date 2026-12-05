// Day 25: text adventure on Intcode. DFS-explore the ship picking up every safe item, walk to the Security
// Checkpoint, then try item subsets (Gray-code order, one drop/take per step) until the floor lets us through.
package main

import (
	"fmt"
	"os"
	"sort"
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

var (
	vm         *VM
	bad        = map[string]bool{"infinite loop": true, "giant electromagnet": true, "molten lava": true, "escape pod": true, "photons": true}
	opposite   = map[string]string{"north": "south", "south": "north", "east": "west", "west": "east"}
	inventory  = map[string]bool{}
	visited    = map[string]bool{}
	checkpoint []string
	exitDir    string
)

func send(cmd string) string {
	for _, c := range cmd + "\n" {
		vm.inp = append(vm.inp, int64(c))
	}
	return run()
}

func run() string {
	vm.Run()
	var sb strings.Builder
	for _, c := range vm.out {
		sb.WriteByte(byte(c))
	}
	vm.out = nil
	return sb.String()
}

func parse(text string) (name string, doors, items []string) {
	mode := 0
	for _, line := range strings.Split(text, "\n") {
		switch {
		case strings.HasPrefix(line, "== ") && strings.HasSuffix(line, " =="):
			name, doors, items, mode = line[3:len(line)-3], nil, nil, 0
		case line == "Doors here lead:":
			mode = 1
		case line == "Items here:":
			mode = 2
		case line == "":
			mode = 0
		case strings.HasPrefix(line, "- ") && mode == 1:
			doors = append(doors, line[2:])
		case strings.HasPrefix(line, "- ") && mode == 2:
			items = append(items, line[2:])
		}
	}
	return
}

func explore(text string, path []string, cameFrom string) {
	name, doors, items := parse(text)
	visited[name] = true
	if name == "Security Checkpoint" {
		checkpoint = append([]string{}, path...)
		for _, d := range doors {
			if d != cameFrom {
				exitDir = d
				break
			}
		}
		return
	}
	for _, it := range items {
		if !bad[it] {
			send("take " + it)
			inventory[it] = true
		}
	}
	for _, d := range doors {
		if d == cameFrom {
			continue
		}
		nxt := send(d)
		nextName, _, _ := parse(nxt)
		if !visited[nextName] || nextName == "Security Checkpoint" {
			explore(nxt, append(append([]string{}, path...), d), opposite[d])
		}
		send(opposite[d])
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
	vm = NewVM(prog)
	explore(run(), nil, "")
	for _, d := range checkpoint {
		send(d)
	}

	var items []string
	for it := range inventory {
		items = append(items, it)
	}
	sort.Strings(items)
	held := map[string]bool{}
	for _, it := range items {
		held[it] = true
	}
	code := ""
	for i := 0; i < 1<<len(items) && code == ""; i++ {
		gray := i ^ (i >> 1)
		want := map[string]bool{}
		for j, it := range items {
			if gray>>j&1 == 1 {
				want[it] = true
			}
		}
		for _, it := range items {
			if held[it] && !want[it] {
				send("drop " + it)
			}
		}
		for _, it := range items {
			if want[it] && !held[it] {
				send("take " + it)
			}
		}
		held = want
		out := send(exitDir)
		if k := strings.Index(out, "typing "); k >= 0 {
			rest := out[k+len("typing "):]
			n := 0
			for n < len(rest) && rest[n] >= '0' && rest[n] <= '9' {
				n++
			}
			if n > 0 && strings.HasPrefix(rest[n:], " on the keypad") {
				code = rest[:n]
			}
		}
	}
	fmt.Println(code)
	fmt.Println("*")
}
