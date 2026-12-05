// Day 4: brute-force the smallest number so md5(key + number) starts with 5 (then 6) hex zeros.
package main

import (
	"crypto/md5"
	"encoding/hex"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func mine(key, prefix string, start int) int {
	n := start
	for {
		sum := md5.Sum([]byte(key + strconv.Itoa(n)))
		if strings.HasPrefix(hex.EncodeToString(sum[:]), prefix) {
			return n
		}
		n++
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	key := strings.TrimSpace(string(b))
	p1 := mine(key, "00000", 1)
	fmt.Println(p1)
	fmt.Println(mine(key, "000000", p1))
}
