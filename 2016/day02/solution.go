// Simulate moves on two keypad layouts; a move onto a blank cell is ignored.
package main

import (
	"fmt"
	"os"
	"strings"
)

func code(pad []string, lines []string) string {
	r, c := 0, 0
	for i, row := range pad {
		if j := strings.IndexByte(row, '5'); j >= 0 {
			r, c = i, j
		}
	}
	out := ""
	for _, ln := range lines {
		for _, ch := range ln {
			nr, nc := r, c
			switch ch {
			case 'U':
				nr--
			case 'D':
				nr++
			case 'L':
				nc--
			case 'R':
				nc++
			}
			if nr >= 0 && nr < len(pad) && nc >= 0 && nc < len(pad[nr]) && pad[nr][nc] != ' ' {
				r, c = nr, nc
			}
		}
		out += string(pad[r][c])
	}
	return out
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Fields(string(data))
	fmt.Println(code([]string{"123", "456", "789"}, lines))
	fmt.Println(code([]string{"  1  ", " 234 ", "56789", " ABC ", "  D  "}, lines))
}
