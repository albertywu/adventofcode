// Every instruction is a linear equation (per axis) between location coordinates:
//
//	X is at a,b -> X = a;  Y is +dx,+dy from X -> Y - X = dx;  Z is between X and Y -> 2Z - X - Y = 0.
//
// Names can be described more than once, so the system is solved jointly: sparse
// Gauss-Jordan elimination modulo a prime. A location is known when its pivot row has
// no free variables left; answers are small integers, mapped back as signed values.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

const P = 2147483647 // 2^31 - 1

func mod(a int64) int64 { return ((a % P) + P) % P }

func inverse(a int64) int64 {
	r, e := int64(1), int64(P-2)
	for e > 0 {
		if e&1 == 1 {
			r = r * a % P
		}
		a = a * a % P
		e >>= 1
	}
	return r
}

type eq struct {
	row map[int]int64
	rhs [2]int64
}

var (
	reAt      = regexp.MustCompile(`^(\w+) is at (-?\d+),(-?\d+)$`)
	reFrom    = regexp.MustCompile(`^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$`)
	reBetween = regexp.MustCompile(`^(\w+) is between (\w+) and (\w+)$`)
)

func atoi(s string) int64 {
	v, err := strconv.ParseInt(strings.TrimPrefix(s, "+"), 10, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func parse(path string) (map[string]int, []eq) {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	ids := map[string]int{}
	id := func(n string) int {
		if _, ok := ids[n]; !ok {
			ids[n] = len(ids)
		}
		return ids[n]
	}
	var eqs []eq
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		if m := reAt.FindStringSubmatch(line); m != nil {
			eqs = append(eqs, eq{map[int]int64{id(m[1]): 1}, [2]int64{atoi(m[2]), atoi(m[3])}})
		} else if m := reFrom.FindStringSubmatch(line); m != nil {
			eqs = append(eqs, eq{map[int]int64{id(m[1]): 1, id(m[4]): -1}, [2]int64{atoi(m[2]), atoi(m[3])}})
		} else if m := reBetween.FindStringSubmatch(line); m != nil {
			row := map[int]int64{id(m[1]): 2}
			row[id(m[2])]--
			row[id(m[3])]--
			for k, v := range row {
				if v == 0 {
					delete(row, k)
				}
			}
			eqs = append(eqs, eq{row, [2]int64{0, 0}})
		} else {
			panic("bad line: " + line)
		}
	}
	return ids, eqs
}

// subScaled does row -= c * other, mod P.
func subScaled(row map[int]int64, c int64, other map[int]int64) {
	for k, b := range other {
		nv := mod(row[k] - c*b%P)
		if nv != 0 {
			row[k] = nv
		} else {
			delete(row, k)
		}
	}
}

type pivot struct {
	row map[int]int64 // without the pivot itself (coefficient 1)
	rhs int64
}

// solve returns the known coordinates on one axis: var id -> value.
func solve(eqs []eq, axis int) map[int]int64 {
	piv := map[int]*pivot{}
	for _, e := range eqs {
		row := map[int]int64{}
		for k, v := range e.row {
			row[k] = mod(v)
		}
		r := mod(e.rhs[axis])
		var hit []int
		for v := range row {
			if _, ok := piv[v]; ok {
				hit = append(hit, v)
			}
		}
		for _, v := range hit {
			c := row[v]
			delete(row, v)
			subScaled(row, c, piv[v].row)
			r = mod(r - c*piv[v].rhs%P)
		}
		if len(row) == 0 {
			continue // redundant (consistent) equation
		}
		p := -1
		for k := range row {
			if p < 0 || k < p {
				p = k
			}
		}
		inv := inverse(row[p])
		delete(row, p)
		for k, v := range row {
			row[k] = v * inv % P
		}
		r = r * inv % P
		for _, pv := range piv {
			if c, ok := pv.row[p]; ok {
				delete(pv.row, p)
				subScaled(pv.row, c, row)
				pv.rhs = mod(pv.rhs - c*r%P)
			}
		}
		piv[p] = &pivot{row, r}
	}
	known := map[int]int64{}
	for v, pv := range piv {
		if len(pv.row) == 0 {
			r := pv.rhs
			if r > P/2 {
				r -= P
			}
			known[v] = r
		}
	}
	return known
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	ids, eqs := parse(path)
	xs, ys := solve(eqs, 0), solve(eqs, 1)
	where := func(n string) string {
		v, ok := ids[n]
		x, okx := xs[v]
		y, oky := ys[v]
		if !ok || !okx || !oky {
			return "unknown"
		}
		return fmt.Sprintf("%d,%d", x, y)
	}
	fmt.Println(where("SHOVEL"))
	fmt.Println(where("X"))
}
