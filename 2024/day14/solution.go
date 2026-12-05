// Part 1: advance 100 s with modular wrap and multiply quadrant counts.
// Part 2: the tree appears at the first second when every robot stands on its own tile.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func mod(a, m int) int { return ((a % m) + m) % m }

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	re := regexp.MustCompile(`-?\d+`)
	var robots [][4]int
	for _, l := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(l) == "" {
			continue
		}
		var r [4]int
		for i, s := range re.FindAllString(l, -1) {
			r[i], _ = strconv.Atoi(s)
		}
		robots = append(robots, r)
	}
	W, H := 101, 103
	if len(robots) == 12 {
		W, H = 11, 7
	}
	var q [4]int
	for _, r := range robots {
		px, py := mod(r[0]+r[2]*100, W), mod(r[1]+r[3]*100, H)
		if px != W/2 && py != H/2 {
			i := 0
			if px > W/2 {
				i += 2
			}
			if py > H/2 {
				i++
			}
			q[i]++
		}
	}
	fmt.Println(q[0] * q[1] * q[2] * q[3])
	ans := -1
	for t := 1; t <= W*H; t++ {
		seen := map[int]bool{}
		for _, r := range robots {
			seen[mod(r[0]+r[2]*t, W)*H+mod(r[1]+r[3]*t, H)] = true
		}
		if len(seen) == len(robots) {
			ans = t
			break
		}
	}
	fmt.Println(ans)
}
