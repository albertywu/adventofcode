// N-body: simulate 1000 steps for energy; axes are independent, so part 2 = LCM of per-axis cycle lengths.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func step(p, v []int) {
	for i := range p {
		for j := range p {
			if p[j] > p[i] {
				v[i]++
			} else if p[j] < p[i] {
				v[i]--
			}
		}
	}
	for i := range p {
		p[i] += v[i]
	}
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func period(a []int) int64 {
	p := append([]int{}, a...)
	v := make([]int, len(a))
	for n := int64(1); ; n++ {
		step(p, v)
		same := true
		for i := range p {
			if p[i] != a[i] || v[i] != 0 {
				same = false
				break
			}
		}
		if same {
			return n
		}
	}
}

func gcd(a, b int64) int64 {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	re := regexp.MustCompile(`-?\d+`)
	var axes [3][]int
	for _, line := range strings.Split(string(data), "\n") {
		m := re.FindAllString(line, -1)
		if len(m) < 3 {
			continue
		}
		for a := 0; a < 3; a++ {
			x, _ := strconv.Atoi(m[a])
			axes[a] = append(axes[a], x)
		}
	}
	var ps, vs [3][]int
	for a := 0; a < 3; a++ {
		ps[a] = append([]int{}, axes[a]...)
		vs[a] = make([]int, len(axes[a]))
	}
	for s := 0; s < 1000; s++ {
		for a := 0; a < 3; a++ {
			step(ps[a], vs[a])
		}
	}
	total := 0
	for i := range ps[0] {
		pot, kin := 0, 0
		for a := 0; a < 3; a++ {
			pot += abs(ps[a][i])
			kin += abs(vs[a][i])
		}
		total += pot * kin
	}
	fmt.Println(total)
	var l int64 = 1
	for a := 0; a < 3; a++ {
		t := period(axes[a])
		l = l / gcd(l, t) * t
	}
	fmt.Println(l)
}
