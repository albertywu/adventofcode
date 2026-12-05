// Recursive-descent parse of the BITS bitstream; returns (version sum, value, next position) per packet.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func num(bits string, from, to int) int {
	v, _ := strconv.ParseInt(bits[from:to], 2, 64)
	return int(v)
}

func parse(bits string, pos int) (int, int, int) {
	version, typeID := num(bits, pos, pos+3), num(bits, pos+3, pos+6)
	pos += 6
	if typeID == 4 {
		value := 0
		for {
			group := bits[pos : pos+5]
			pos += 5
			value = value*16 + num(group, 1, 5)
			if group[0] == '0' {
				break
			}
		}
		return version, value, pos
	}
	var vals []int
	if bits[pos] == '0' {
		end := pos + 16 + num(bits, pos+1, pos+16)
		pos += 16
		for pos < end {
			v, val, p := parse(bits, pos)
			version += v
			vals = append(vals, val)
			pos = p
		}
	} else {
		count := num(bits, pos+1, pos+12)
		pos += 12
		for i := 0; i < count; i++ {
			v, val, p := parse(bits, pos)
			version += v
			vals = append(vals, val)
			pos = p
		}
	}
	value := 0
	switch typeID {
	case 0:
		for _, x := range vals {
			value += x
		}
	case 1:
		value = 1
		for _, x := range vals {
			value *= x
		}
	case 2, 3:
		value = vals[0]
		for _, x := range vals {
			if (typeID == 2 && x < value) || (typeID == 3 && x > value) {
				value = x
			}
		}
	case 5:
		if vals[0] > vals[1] {
			value = 1
		}
	case 6:
		if vals[0] < vals[1] {
			value = 1
		}
	default:
		if vals[0] == vals[1] {
			value = 1
		}
	}
	return version, value, pos
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var sb strings.Builder
	for _, c := range strings.TrimSpace(string(data)) {
		v, _ := strconv.ParseInt(string(c), 16, 64)
		sb.WriteString(fmt.Sprintf("%04b", v))
	}
	versionSum, value, _ := parse(sb.String(), 0)
	fmt.Println(versionSum)
	fmt.Println(value)
}
