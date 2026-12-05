// Day 22: part 1 wraps within the flat map. Part 2 folds the net into a cube: BFS over the 50x50 faces rolling a 3D
// frame (normal, right, down) from face to face; leaving a face, the neighbour is the face whose normal equals the
// direction of travel, and the position along the shared edge is matched via the edge's 3D direction.
package main

import (
	"fmt"
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type V [3]int
type Frame struct{ n, r, d V }

func neg(v V) V { return V{-v[0], -v[1], -v[2]} }

var (
	grid   []string
	H, W   int
	N      int
	frames = map[[2]int]Frame{}
	DR     = [][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}}
)

func vec(f Frame, k int) V { return []V{f.r, f.d, neg(f.r), neg(f.d)}[k] }

func inside(r, c int) bool {
	return r >= 0 && r < H && c >= 0 && c < W && grid[r][c] != ' '
}

type stepFn func(r, c, f int) (int, int, int)

func stepFlat(r, c, f int) (int, int, int) {
	dr, dc := DR[f][0], DR[f][1]
	nr, nc := r+dr, c+dc
	if !inside(nr, nc) {
		nr, nc = r, c
		for inside(nr-dr, nc-dc) {
			nr -= dr
			nc -= dc
		}
	}
	return nr, nc, f
}

func stepCube(r, c, f int) (int, int, int) {
	nr, nc := r+DR[f][0], c+DR[f][1]
	if inside(nr, nc) {
		return nr, nc, f
	}
	fm := frames[[2]int{r / N, c / N}]
	travel := vec(fm, f)
	var target [2]int
	for k, g := range frames {
		if g.n == travel {
			target = k
		}
	}
	gm := frames[target]
	nf := -1
	for k := 0; k < 4; k++ {
		if vec(gm, k) == neg(fm.n) {
			nf = k
		}
	}
	var edge V
	for _, v := range []V{fm.r, neg(fm.r), fm.d, neg(fm.d)} {
		if v != travel && v != neg(travel) {
			edge = v
			break
		}
	}
	lr, lc := r%N, c%N
	var t int
	switch edge {
	case fm.r:
		t = lc
	case neg(fm.r):
		t = N - 1 - lc
	case fm.d:
		t = lr
	default:
		t = N - 1 - lr
	}
	alongR, alongC := N-1-t, N-1-t
	if edge == gm.d {
		alongR = t
	}
	if edge == gm.r {
		alongC = t
	}
	var rr, cc int
	switch nf {
	case 0:
		rr, cc = alongR, 0
	case 2:
		rr, cc = alongR, N-1
	case 1:
		rr, cc = 0, alongC
	default:
		rr, cc = N-1, alongC
	}
	return target[0]*N + rr, target[1]*N + cc, nf
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	raw := strings.Split(string(data), "\n")
	sep := 0
	for raw[sep] != "" {
		sep++
	}
	H = sep
	for _, l := range raw[:sep] {
		W = max(W, len(l))
	}
	tiles := 0
	for _, l := range raw[:sep] {
		l += strings.Repeat(" ", W-len(l))
		grid = append(grid, l)
		tiles += len(l) - strings.Count(l, " ")
	}
	N = int(math.Round(math.Sqrt(float64(tiles) / 6)))
	moves := regexp.MustCompile(`\d+|[LR]`).FindAllString(raw[sep+1], -1)

	start := [2]int{0, strings.IndexFunc(grid[0], func(r rune) bool { return r != ' ' }) / N}
	frames[start] = Frame{V{0, 0, 1}, V{1, 0, 0}, V{0, 1, 0}}
	queue := [][2]int{start}
	for h := 0; h < len(queue); h++ {
		fc := queue[h]
		f := frames[fc]
		type cand struct {
			dr, dc int
			nw     Frame
		}
		for _, cd := range []cand{
			{0, 1, Frame{f.r, neg(f.n), f.d}}, {0, -1, Frame{neg(f.r), f.n, f.d}},
			{1, 0, Frame{f.d, f.r, neg(f.n)}}, {-1, 0, Frame{neg(f.d), f.r, f.n}},
		} {
			nb := [2]int{fc[0] + cd.dr, fc[1] + cd.dc}
			if _, ok := frames[nb]; !ok && nb[0] >= 0 && nb[1] >= 0 && nb[0]*N < H && nb[1]*N < W && grid[nb[0]*N][nb[1]*N] != ' ' {
				frames[nb] = cd.nw
				queue = append(queue, nb)
			}
		}
	}
	walk := func(step stepFn) int {
		r, c, f := 0, strings.Index(grid[0], "."), 0
		for _, tok := range moves {
			switch tok {
			case "L":
				f = (f + 3) % 4
			case "R":
				f = (f + 1) % 4
			default:
				n, _ := strconv.Atoi(tok)
				for i := 0; i < n; i++ {
					nr, nc, nf := step(r, c, f)
					if grid[nr][nc] == '#' {
						break
					}
					r, c, f = nr, nc, nf
				}
			}
		}
		return 1000*(r+1) + 4*(c+1) + f
	}
	fmt.Println(walk(stepFlat))
	fmt.Println(walk(stepCube))
}
