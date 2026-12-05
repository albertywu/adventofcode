// Knot hash: p1 = one round on comma-separated lengths; p2 = 64 rounds on ASCII bytes + suffix, xor-densed to hex.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func rounds(lengths []int, n int) []int {
	lst := make([]int, 256)
	for i := range lst {
		lst[i] = i
	}
	pos, skip := 0, 0
	for r := 0; r < n; r++ {
		for _, l := range lengths {
			for i := 0; i < l/2; i++ {
				a, b := (pos+i)%256, (pos+l-1-i)%256
				lst[a], lst[b] = lst[b], lst[a]
			}
			pos = (pos + l + skip) % 256
			skip++
		}
	}
	return lst
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	raw := strings.TrimSpace(string(data))
	var nums []int
	for _, s := range strings.Split(raw, ",") {
		v, _ := strconv.Atoi(strings.TrimSpace(s))
		nums = append(nums, v)
	}
	l := rounds(nums, 1)
	fmt.Println(l[0] * l[1])
	var bs []int
	for _, c := range []byte(raw) {
		bs = append(bs, int(c))
	}
	bs = append(bs, 17, 31, 73, 47, 23)
	sparse := rounds(bs, 64)
	out := ""
	for i := 0; i < 16; i++ {
		x := 0
		for j := 0; j < 16; j++ {
			x ^= sparse[i*16+j]
		}
		out += fmt.Sprintf("%02x", x)
	}
	fmt.Println(out)
}
