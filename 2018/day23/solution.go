// Part 1: count bots within strongest bot's radius. Part 2: best-first octree subdivision keyed by
// (-bots in range, min distance to origin, size); the first unit cell popped is optimal.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type bot struct{ x, y, z, r int64 }

type cell struct{ nc, d, s, x, y, z int64 }

type pq []cell

func (p pq) Len() int { return len(p) }
func (p pq) Less(i, j int) bool {
	a, b := p[i], p[j]
	if a.nc != b.nc {
		return a.nc < b.nc
	}
	if a.d != b.d {
		return a.d < b.d
	}
	return a.s < b.s
}
func (p pq) Swap(i, j int) { p[i], p[j] = p[j], p[i] }
func (p *pq) Push(v any)   { *p = append(*p, v.(cell)) }
func (p *pq) Pop() any {
	old := *p
	v := old[len(old)-1]
	*p = old[:len(old)-1]
	return v
}

func abs(a int64) int64 {
	if a < 0 {
		return -a
	}
	return a
}

func gap(lo, hi, v int64) int64 {
	if v < lo {
		return lo - v
	}
	if v > hi {
		return v - hi
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	var bots []bot
	for _, l := range strings.Split(string(data), "\n") {
		m := re.FindAllString(l, -1)
		if len(m) < 4 {
			continue
		}
		var v [4]int64
		for i := 0; i < 4; i++ {
			v[i], _ = strconv.ParseInt(m[i], 10, 64)
		}
		bots = append(bots, bot{v[0], v[1], v[2], v[3]})
	}
	st := bots[0]
	for _, b := range bots {
		if b.r > st.r {
			st = b
		}
	}
	p1 := 0
	for _, b := range bots {
		if abs(b.x-st.x)+abs(b.y-st.y)+abs(b.z-st.z) <= st.r {
			p1++
		}
	}
	count := func(x, y, z, s int64) int64 {
		var n int64
		for _, b := range bots {
			if gap(x, x+s-1, b.x)+gap(y, y+s-1, b.y)+gap(z, z+s-1, b.z) <= b.r {
				n++
			}
		}
		return n
	}
	mind := func(x, y, z, s int64) int64 {
		return gap(x, x+s-1, 0) + gap(y, y+s-1, 0) + gap(z, z+s-1, 0)
	}
	var ext int64
	for _, b := range bots {
		for _, c := range []int64{b.x, b.y, b.z} {
			if abs(c)+b.r > ext {
				ext = abs(c) + b.r
			}
		}
	}
	var size int64 = 1
	for size <= 2*ext {
		size *= 2
	}
	o := -size / 2
	h := &pq{{-count(o, o, o, size), mind(o, o, o, size), size, o, o, o}}
	var p2 int64
	for h.Len() > 0 {
		c := heap.Pop(h).(cell)
		if c.s == 1 {
			p2 = c.d
			break
		}
		half := c.s / 2
		for _, dx := range []int64{0, half} {
			for _, dy := range []int64{0, half} {
				for _, dz := range []int64{0, half} {
					x, y, z := c.x+dx, c.y+dy, c.z+dz
					heap.Push(h, cell{-count(x, y, z, half), mind(x, y, z, half), half, x, y, z})
				}
			}
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
