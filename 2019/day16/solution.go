// Day 16: part 1 simulates FFT directly (prefix sums per phase); part 2's offset is in the second half, where each
// output digit is just the suffix sum of the digits after it, so only the tail from the offset is computed.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func fft(d []int) []int {
	n := len(d)
	pre := make([]int, n+1)
	for i, x := range d {
		pre[i+1] = pre[i] + x
	}
	out := make([]int, n)
	for i := 0; i < n; i++ {
		s, sign := 0, 1
		for k := i; k < n; k += 2 * (i + 1) {
			e := k + i + 1
			if e > n {
				e = n
			}
			s += sign * (pre[e] - pre[k])
			sign = -sign
		}
		if s < 0 {
			s = -s
		}
		out[i] = s % 10
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	text := strings.TrimSpace(string(data))
	digits := make([]int, len(text))
	for i, c := range text {
		digits[i] = int(c - '0')
	}
	d := digits
	for p := 0; p < 100; p++ {
		d = fft(d)
	}
	for _, x := range d[:8] {
		fmt.Print(x)
	}
	fmt.Println()

	offset, _ := strconv.Atoi(text[:7])
	total := len(digits) * 10000
	if offset < total/2 {
		panic("offset not in second half")
	}
	tail := make([]int, total-offset)
	for i := range tail {
		tail[i] = digits[(offset+i)%len(digits)]
	}
	for p := 0; p < 100; p++ {
		s := 0
		for i := len(tail) - 1; i >= 0; i-- {
			s = (s + tail[i]) % 10
			tail[i] = s
		}
	}
	for _, x := range tail[:8] {
		fmt.Print(x)
	}
	fmt.Println()
}
