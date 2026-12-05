// BFS over (room, path) states; doors open per MD5(passcode+path). Part 1 = first path to the vault,
// part 2 = length of the longest path that reaches it (paths stop at the vault).
package main

import (
	"crypto/md5"
	"encoding/hex"
	"fmt"
	"os"
	"strings"
)

type state struct {
	x, y int
	path string
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	pw := strings.TrimSpace(string(b))
	dirs := []struct {
		c      byte
		dx, dy int
	}{{'U', 0, -1}, {'D', 0, 1}, {'L', -1, 0}, {'R', 1, 0}}

	shortest, longest := "", 0
	found := false
	level := []state{{0, 0, ""}}
	for len(level) > 0 {
		var next []state
		for _, s := range level {
			if s.x == 3 && s.y == 3 {
				if !found {
					shortest, found = s.path, true
				}
				longest = len(s.path)
				continue
			}
			sum := md5.Sum([]byte(pw + s.path))
			h := hex.EncodeToString(sum[:2])
			for i, d := range dirs {
				nx, ny := s.x+d.dx, s.y+d.dy
				if strings.IndexByte("bcdef", h[i]) >= 0 && nx >= 0 && nx < 4 && ny >= 0 && ny < 4 {
					next = append(next, state{nx, ny, s.path + string(d.c)})
				}
			}
		}
		level = next
	}
	fmt.Println(shortest)
	fmt.Println(longest)
}
