// Day 24: part 1 intersects 2D paths with exact big.Int cross products. Part 2: cross-product equations of 3 hailstones are linear in (p, v);
// solve the 6x6 system by Gaussian elimination modulo the prime 2**61-1 (the true solution is a small integer, so it is recovered exactly).
package main

import (
	"fmt"
	"math/big"
	"math/bits"
	"os"
	"strconv"
	"strings"
)

const M = (1 << 61) - 1

type vec [3]int64
type stone struct{ p, v vec }

func mulmod(a, b uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	r := (lo & M) + (lo >> 61) | 0
	r += hi << 3
	r = (r & M) + (r >> 61)
	r = (r & M) + (r >> 61)
	if r >= M {
		r -= M
	}
	return r
}

func powmod(b, e uint64) uint64 {
	r := uint64(1)
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			r = mulmod(r, b)
		}
		b = mulmod(b, b)
	}
	return r
}

func tomod(x int64) uint64 {
	r := x % M
	if r < 0 {
		r += M
	}
	return uint64(r)
}

func cross(a, b vec) vec {
	return vec{a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]}
}
func sub(a, b vec) vec { return vec{a[0] - b[0], a[1] - b[1], a[2] - b[2]} }

func parse3(s string) vec {
	var out vec
	for i, f := range strings.Split(s, ",") {
		out[i], _ = strconv.ParseInt(strings.TrimSpace(f), 10, 64)
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var stones []stone
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		parts := strings.Split(line, "@")
		stones = append(stones, stone{parse3(parts[0]), parse3(parts[1])})
	}
	lo, hi := big.NewInt(200000000000000), big.NewInt(400000000000000)
	count := 0
	B := big.NewInt
	for i := range stones {
		a := stones[i]
		for j := i + 1; j < len(stones); j++ {
			b := stones[j]
			den := a.v[0]*b.v[1] - a.v[1]*b.v[0]
			if den == 0 {
				continue
			}
			dx, dy := b.p[0]-a.p[0], b.p[1]-a.p[1]
			tn := dx*b.v[1] - dy*b.v[0]
			sn := dx*a.v[1] - dy*a.v[0]
			if den < 0 {
				den, tn, sn = -den, -tn, -sn
			}
			if tn < 0 || sn < 0 {
				continue
			}
			ok := true
			for k := 0; k < 2; k++ {
				x := new(big.Int).Mul(B(a.p[k]), B(den))
				x.Add(x, new(big.Int).Mul(B(tn), B(a.v[k])))
				if x.Cmp(new(big.Int).Mul(lo, B(den))) < 0 || x.Cmp(new(big.Int).Mul(hi, B(den))) > 0 {
					ok = false
				}
			}
			if ok {
				count++
			}
		}
	}
	fmt.Println(count)

	p1, v1 := stones[0].p, stones[0].v
	var m [6][7]uint64
	row := 0
	for _, s := range stones[1:3] {
		dv, dp := sub(v1, s.v), sub(p1, s.p)
		rhs := sub(cross(p1, v1), cross(s.p, s.v))
		coef := [3][6]int64{
			{0, dv[2], -dv[1], 0, -dp[2], dp[1]},
			{-dv[2], 0, dv[0], dp[2], 0, -dp[0]},
			{dv[1], -dv[0], 0, -dp[1], dp[0], 0},
		}
		for k := 0; k < 3; k++ {
			for c := 0; c < 6; c++ {
				m[row][c] = tomod(coef[k][c])
			}
			m[row][6] = tomod(rhs[k])
			row++
		}
	}
	for col := 0; col < 6; col++ {
		piv := col
		for m[piv][col] == 0 {
			piv++
		}
		m[col], m[piv] = m[piv], m[col]
		inv := powmod(m[col][col], M-2)
		for c := 0; c < 7; c++ {
			m[col][c] = mulmod(m[col][c], inv)
		}
		for r := 0; r < 6; r++ {
			if r != col && m[r][col] != 0 {
				f := m[r][col]
				for c := 0; c < 7; c++ {
					m[r][c] = (m[r][c] + M - mulmod(f, m[col][c])) % M
				}
			}
		}
	}
	var sum int64
	for i := 0; i < 3; i++ {
		x := int64(m[i][6])
		if m[i][6] > M/2 {
			x -= M
		}
		sum += x
	}
	fmt.Println(sum)
}
