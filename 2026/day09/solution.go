// Every non-# tile is a trace with exactly two connections. Model each pair of
// neighbouring trace tiles as an edge that is on, off or unknown, and propagate:
//   - a tile with two on edges turns its other edges off;
//   - a tile whose on + unknown edges number exactly two turns them all on.
//
// A tile's shape is known once all its edges are known.
// Part 1 uses only those rules. Part 2 also needs one closed loop through every tile:
// an edge joining the two ends of the same path is off unless it closes the full
// loop. If propagation stalls, branch on an edge (undoing through a trail).
package main

import (
	"errors"
	"fmt"
	"os"
	"strings"
)

const (
	up    = 1
	right = 2
	down  = 4
	left  = 8
)

var shapes = map[byte]int{'|': up | down, '-': left | right, 'F': down | right, '7': down | left, 'L': up | right, 'J': up | left}
var cost = map[int]int64{up | down: 2, left | right: 3, down | right: 5, down | left: 7, up | right: 11, up | left: 13}

var errContradiction = errors.New("contradiction")

type undoEntry struct{ kind, a, b int } // kind 0: edge a reset; 1: on--; 2: end[a] = b

type board struct {
	loop             bool
	n, on            int
	pos              [][2]int
	eu, ev, edir     []int
	inc              [][]int
	state, end       []int
	trail            []undoEntry
	queue            []int
}

func newBoard(grid []string, loop bool) (*board, error) {
	b := &board{loop: loop}
	cid := map[[2]int]int{}
	for r, row := range grid {
		for c := 0; c < len(row); c++ {
			if row[c] != '#' {
				cid[[2]int{r, c}] = len(b.pos)
				b.pos = append(b.pos, [2]int{r, c})
			}
		}
	}
	b.n = len(b.pos)
	b.inc = make([][]int, b.n)
	for i, p := range b.pos {
		for _, d := range [][3]int{{right, 0, 1}, {down, 1, 0}} {
			if j, ok := cid[[2]int{p[0] + d[1], p[1] + d[2]}]; ok {
				e := len(b.eu)
				b.eu = append(b.eu, i)
				b.ev = append(b.ev, j)
				b.edir = append(b.edir, d[0])
				b.inc[i] = append(b.inc[i], e)
				b.inc[j] = append(b.inc[j], e)
			}
		}
	}
	b.state = make([]int, len(b.eu))
	for e := range b.state {
		b.state[e] = -1
	}
	b.end = make([]int, b.n) // for a path endpoint: the other endpoint
	for i := range b.end {
		b.end[i] = i
	}
	for i, p := range b.pos {
		if m, ok := shapes[grid[p[0]][p[1]]]; ok {
			have := 0
			for _, e := range b.inc[i] {
				d := b.direction(e, i)
				have |= d
				val := 0
				if m&d != 0 {
					val = 1
				}
				if err := b.set(e, val); err != nil {
					return nil, err
				}
			}
			if m&^have != 0 {
				return nil, errors.New("fixed tile points at an obstruction")
			}
		}
		b.queue = append(b.queue, i)
	}
	return b, b.propagate()
}

func (b *board) direction(e, x int) int {
	if x == b.eu[e] {
		return b.edir[e]
	}
	if b.edir[e] == right {
		return left
	}
	return up
}

func (b *board) set(e, val int) error {
	if b.state[e] == val {
		return nil
	}
	if b.state[e] != -1 {
		return errContradiction
	}
	b.state[e] = val
	b.trail = append(b.trail, undoEntry{0, e, 0})
	u, v := b.eu[e], b.ev[e]
	if val == 1 {
		b.on++
		b.trail = append(b.trail, undoEntry{1, 0, 0})
		if b.loop {
			a, c := b.end[u], b.end[v]
			if a == v { // this edge closes a loop: it must be the whole board
				if b.on != b.n {
					return errContradiction
				}
			} else {
				b.trail = append(b.trail, undoEntry{2, a, b.end[a]}, undoEntry{2, c, b.end[c]})
				b.end[a], b.end[c] = c, a
				if b.on+1 != b.n { // joining a and c now would close a short loop
					for _, f := range b.inc[a] {
						if b.state[f] == -1 && (b.eu[f] == c || b.ev[f] == c) {
							if err := b.set(f, 0); err != nil {
								return err
							}
						}
					}
				}
			}
		}
	}
	b.queue = append(b.queue, u, v)
	return nil
}

func (b *board) propagate() error {
	for len(b.queue) > 0 {
		x := b.queue[len(b.queue)-1]
		b.queue = b.queue[:len(b.queue)-1]
		on, unknown := 0, 0
		for _, e := range b.inc[x] {
			if b.state[e] == 1 {
				on++
			} else if b.state[e] == -1 {
				unknown++
			}
		}
		if on > 2 || on+unknown < 2 {
			return errContradiction
		}
		if unknown > 0 && (on == 2 || on+unknown == 2) {
			val := 1
			if on == 2 {
				val = 0
			}
			for _, e := range b.inc[x] {
				if b.state[e] == -1 {
					if err := b.set(e, val); err != nil {
						return err
					}
				}
			}
		}
	}
	return nil
}

func (b *board) undo(mark int) {
	b.queue = b.queue[:0]
	for len(b.trail) > mark {
		t := b.trail[len(b.trail)-1]
		b.trail = b.trail[:len(b.trail)-1]
		switch t.kind {
		case 0:
			b.state[t.a] = -1
		case 1:
			b.on--
		default:
			b.end[t.a] = t.b
		}
	}
}

// search is a depth-first search over unknown edges until every tile has its two edges.
func (b *board) search() bool {
	e := -1
	for i, s := range b.state {
		if s == -1 {
			e = i
			break
		}
	}
	if e < 0 {
		return b.on == b.n
	}
	for _, val := range []int{1, 0} {
		mark := len(b.trail)
		if b.set(e, val) == nil && b.propagate() == nil && b.search() {
			return true
		}
		b.undo(mark)
	}
	return false
}

func (b *board) printTime() int64 {
	var total int64
	for i, p := range b.pos {
		mask, known := 0, true
		for _, e := range b.inc[i] {
			if b.state[e] == -1 {
				known = false
			} else if b.state[e] == 1 {
				mask |= b.direction(e, i)
			}
		}
		if known {
			total += cost[mask] * int64(1+p[0]+1000*p[1])
		}
	}
	return total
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
	var grid []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" {
			grid = append(grid, l)
		}
	}
	b1, err := newBoard(grid, false)
	if err != nil {
		panic(err)
	}
	fmt.Println(b1.printTime())
	b2, err := newBoard(grid, true)
	if err != nil || !b2.search() {
		panic("no single loop")
	}
	fmt.Println(b2.printTime())
}
