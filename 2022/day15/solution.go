// Day 15: part 1 merges per-sensor intervals on one row; part 2 intersects the diagonals just outside each sensor's
// diamond (the lone gap must lie on such a crossing) and tests candidates against every sensor.
package main

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
)

type sensor struct{ sx, sy, bx, by, r int }

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var S []sensor
	big := 0
	re := regexp.MustCompile(`-?\d+`)
	for _, l := range regexp.MustCompile(`(?m)^Sensor.*$`).FindAllString(string(data), -1) {
		m := re.FindAllString(l, -1)
		var v [4]int
		for i := range v {
			v[i], _ = strconv.Atoi(m[i])
			big = max(big, abs(v[i]))
		}
		S = append(S, sensor{v[0], v[1], v[2], v[3], abs(v[0]-v[2]) + abs(v[1]-v[3])})
	}
	ROW, LIM := 2000000, 4000000
	if big <= 100 {
		ROW, LIM = 10, 20
	}
	var iv [][2]int
	for _, s := range S {
		if w := s.r - abs(s.sy-ROW); w >= 0 {
			iv = append(iv, [2]int{s.sx - w, s.sx + w})
		}
	}
	sort.Slice(iv, func(i, j int) bool { return iv[i][0] < iv[j][0] })
	covered, hi, started := 0, 0, false
	for _, p := range iv {
		if !started || p[0] > hi {
			covered += p[1] - p[0] + 1
			hi, started = p[1], true
		} else if p[1] > hi {
			covered += p[1] - hi
			hi = p[1]
		}
	}
	beacons := map[int]bool{}
	for _, s := range S {
		if s.by == ROW {
			beacons[s.bx] = true
		}
	}
	fmt.Println(covered - len(beacons))

	asc, desc := map[int]bool{}, map[int]bool{}
	for _, s := range S {
		for _, d := range []int{s.r + 1, -s.r - 1} {
			asc[s.sy-s.sx+d] = true
			desc[s.sy+s.sx+d] = true
		}
	}
	for a := range asc {
		for b := range desc {
			if (a+b)%2 != 0 {
				continue
			}
			x, y := (b-a)/2, (a+b)/2
			if x < 0 || x > LIM || y < 0 || y > LIM {
				continue
			}
			ok := true
			for _, s := range S {
				if abs(x-s.sx)+abs(y-s.sy) <= s.r {
					ok = false
					break
				}
			}
			if ok {
				fmt.Println(x*4000000 + y)
				return
			}
		}
	}
}
