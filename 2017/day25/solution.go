// Parse the blueprint, simulate the Turing machine on a flat byte tape, count the ones.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

type rule struct {
	write, move int
	next        int
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	f, err := os.Open(path)
	if err != nil {
		panic(err)
	}
	var rules [26][2]rule
	var state, steps, curState, curVal, w, mv, nx int
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		switch {
		case strings.HasPrefix(line, "Begin in state"):
			state = int(line[len(line)-2] - 'A')
		case strings.HasPrefix(line, "Perform"):
			fmt.Sscanf(line, "Perform a diagnostic checksum after %d steps.", &steps)
		case strings.HasPrefix(line, "In state"):
			curState = int(line[len(line)-2] - 'A')
		case strings.HasPrefix(line, "If the current value is"):
			curVal = int(line[len(line)-2] - '0')
		case strings.HasPrefix(line, "- Write"):
			w = int(line[len(line)-2] - '0')
		case strings.HasPrefix(line, "- Move"):
			mv = -1
			if strings.Contains(line, "right") {
				mv = 1
			}
		case strings.HasPrefix(line, "- Continue"):
			nx = int(line[len(line)-2] - 'A')
			rules[curState][curVal] = rule{w, mv, nx}
		}
	}
	tape := make([]byte, 2*steps+3)
	pos := steps + 1
	for i := 0; i < steps; i++ {
		r := rules[state][tape[pos]]
		tape[pos] = byte(r.write)
		pos += r.move
		state = r.next
	}
	ones := 0
	for _, v := range tape {
		ones += int(v)
	}
	fmt.Println(ones)
	fmt.Println("*")
}
