// Discrete log of the card key by repeated multiplication (subject 7, mod 20201227), then transform the door key. Part 2 is the free star.
package main

import (
	"fmt"
	"os"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	f, _ := os.Open(path)
	var card, door int64
	fmt.Fscan(f, &card, &door)
	const m = 20201227
	var v, loops int64 = 1, 0
	for v != card {
		v = v * 7 % m
		loops++
	}
	var key int64 = 1
	for i := int64(0); i < loops; i++ {
		key = key * door % m
	}
	fmt.Println(key)
	fmt.Println("*")
}
