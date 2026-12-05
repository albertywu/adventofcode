// Each machine is a 2x2 linear system solved with Cramer's rule; keep non-negative integer solutions.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func cost(ax, ay, bx, by, px, py, limit int64) int64 {
	det := ax*by - ay*bx
	if det == 0 {
		return 0
	}
	n1, n2 := px*by-py*bx, ax*py-ay*px
	if n1%det != 0 || n2%det != 0 {
		return 0
	}
	na, nb := n1/det, n2/det
	if na < 0 || nb < 0 || (limit > 0 && (na > limit || nb > limit)) {
		return 0
	}
	return 3*na + nb
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`\d+`)
	const off = int64(10000000000000)
	var p1, p2 int64
	for _, blk := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		var v []int64
		for _, s := range re.FindAllString(blk, -1) {
			n, _ := strconv.ParseInt(s, 10, 64)
			v = append(v, n)
		}
		p1 += cost(v[0], v[1], v[2], v[3], v[4], v[5], 100)
		p2 += cost(v[0], v[1], v[2], v[3], v[4]+off, v[5]+off, 0)
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
