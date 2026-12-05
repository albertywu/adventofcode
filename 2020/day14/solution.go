// Emulate both decoders; v2 enumerates all submasks of the floating bits.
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
	mem1 := map[uint64]uint64{}
	mem2 := map[uint64]uint64{}
	var ones, fl uint64
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "mask") {
			m := strings.Split(line, " = ")[1]
			ones, _ = strconv.ParseUint(strings.ReplaceAll(m, "X", "0"), 2, 64)
			fl, _ = strconv.ParseUint(strings.ReplaceAll(strings.ReplaceAll(m, "1", "0"), "X", "1"), 2, 64)
		} else if line != "" {
			var a, v uint64
			fmt.Sscanf(line, "mem[%d] = %d", &a, &v)
			mem1[a] = (v & fl) | ones
			base := (a | ones) &^ fl
			s := fl
			for {
				mem2[base|s] = v
				if s == 0 {
					break
				}
				s = (s - 1) & fl
			}
		}
	}
	var t1, t2 uint64
	for _, v := range mem1 {
		t1 += v
	}
	for _, v := range mem2 {
		t2 += v
	}
	fmt.Println(t1)
	fmt.Println(t2)
}
