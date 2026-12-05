// Align scanners to scanner 0: for each of the 24 rotations, vote on translation offsets; >= 12 votes = match.
package main

import (
	"fmt"
	"os"
	"strings"
)

type P [3]int
type Rot struct{ perm, sign [3]int }

func rotations() []Rot {
	perms := [][3]int{{0, 1, 2}, {0, 2, 1}, {1, 0, 2}, {1, 2, 0}, {2, 0, 1}, {2, 1, 0}}
	var out []Rot
	for _, perm := range perms {
		parity := 0
		for i := 0; i < 3; i++ {
			for j := i + 1; j < 3; j++ {
				if perm[i] > perm[j] {
					parity++
				}
			}
		}
		for m := 0; m < 8; m++ {
			var sign [3]int
			neg := 0
			for b := 0; b < 3; b++ {
				sign[b] = 1
				if m>>b&1 == 1 {
					sign[b] = -1
					neg++
				}
			}
			if (parity+neg)%2 == 0 {
				out = append(out, Rot{perm, sign})
			}
		}
	}
	return out
}

func (r Rot) apply(p P) P {
	var q P
	for i := 0; i < 3; i++ {
		q[i] = r.sign[i] * p[r.perm[i]]
	}
	return q
}

var rots = rotations()

func align(known, beacons []P) (P, []P, bool) {
	for _, r := range rots {
		rotated := make([]P, len(beacons))
		for i, p := range beacons {
			rotated[i] = r.apply(p)
		}
		votes := map[P]int{}
		for _, k := range known {
			for _, p := range rotated {
				off := P{k[0] - p[0], k[1] - p[1], k[2] - p[2]}
				votes[off]++
				if votes[off] >= 12 {
					world := make([]P, len(rotated))
					for i, q := range rotated {
						world[i] = P{q[0] + off[0], q[1] + off[1], q[2] + off[2]}
					}
					return off, world, true
				}
			}
		}
	}
	return P{}, nil, false
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var scanners [][]P
	for _, block := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		var s []P
		for _, l := range strings.Split(block, "\n")[1:] {
			var p P
			fmt.Sscanf(l, "%d,%d,%d", &p[0], &p[1], &p[2])
			s = append(s, p)
		}
		scanners = append(scanners, s)
	}
	placed := map[int]P{0: {}}
	beacons := map[P]bool{}
	for _, p := range scanners[0] {
		beacons[p] = true
	}
	pending := []int{0}
	for len(pending) > 0 {
		base := pending[len(pending)-1]
		pending = pending[:len(pending)-1]
		for i := range scanners {
			if _, ok := placed[i]; ok {
				continue
			}
			if off, world, ok := align(scanners[base], scanners[i]); ok {
				placed[i] = off
				scanners[i] = world
				for _, p := range world {
					beacons[p] = true
				}
				pending = append(pending, i)
			}
		}
	}
	fmt.Println(len(beacons))
	best := 0
	for _, p := range placed {
		for _, q := range placed {
			if d := abs(p[0]-q[0]) + abs(p[1]-q[1]) + abs(p[2]-q[2]); d > best {
				best = d
			}
		}
	}
	fmt.Println(best)
}
