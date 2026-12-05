// Brute-force md5(door id + counter) for hashes starting with five zeros; part 1 reads the 6th hex digit in order,
// part 2 uses it as a position and the 7th digit as the character.
package main

import (
	"crypto/md5"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	id := strings.TrimSpace(string(data))
	const hex = "0123456789abcdef"
	p1 := ""
	p2 := []byte("________")
	found := 0
	for i := 0; found < 8; i++ {
		h := md5.Sum([]byte(id + strconv.Itoa(i)))
		if h[0] != 0 || h[1] != 0 || h[2]>>4 != 0 {
			continue
		}
		sixth := h[2] & 15
		if len(p1) < 8 {
			p1 += string(hex[sixth])
		}
		if sixth < 8 && p2[sixth] == '_' {
			p2[sixth] = hex[h[3]>>4]
			found++
		}
	}
	fmt.Println(p1)
	fmt.Println(string(p2))
}
