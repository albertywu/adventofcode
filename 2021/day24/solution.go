// The program is 14 near-identical blocks: "div z 1" blocks push (digit index, add-y constant), "div z 26" blocks pop
// and force digit[j] = digit[i] + push_const + check_const. Solve each pair independently for max and min.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	arg := func(n int) int {
		v, _ := strconv.Atoi(strings.Fields(lines[n])[2])
		return v
	}
	type entry struct{ idx, c int }
	var stack []entry
	var hi, lo [14]int
	for k := 0; k < 14; k++ {
		div, check, c := arg(18*k+4), arg(18*k+5), arg(18*k+15)
		if div == 1 {
			stack = append(stack, entry{k, c})
			continue
		}
		e := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		d := e.c + check // digit[k] = digit[e.idx] + d
		hi[e.idx] = min(9, 9-d)
		hi[k] = hi[e.idx] + d
		lo[e.idx] = max(1, 1-d)
		lo[k] = lo[e.idx] + d
	}
	var a, b strings.Builder
	for k := 0; k < 14; k++ {
		a.WriteString(strconv.Itoa(hi[k]))
		b.WriteString(strconv.Itoa(lo[k]))
	}
	fmt.Println(a.String())
	fmt.Println(b.String())
}
