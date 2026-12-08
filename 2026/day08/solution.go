// Step N appends the N letters starting at the Nth letter, reversed, so after step N the
// string has L0 + N(N+1)/2 letters. A letter at any index can be traced back to the earlier
// letter it was copied from without building the string.
package main

import (
	"fmt"
	"math"
	"os"
	"regexp"
	"strconv"
)

const shift = 100000000000000 // part 2 offset to the password start

func parse(path string) (string, int64, int64) {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	text := string(data)
	get := func(re string) string { return regexp.MustCompile(re).FindStringSubmatch(text)[1] }
	start, _ := strconv.ParseInt(get(`Password start: (\d+)`), 10, 64)
	length, _ := strconv.ParseInt(get(`Password length: (\d+)`), 10, 64)
	return get(`Seed: (\w+)`), start, length
}

// letter returns the letter at 0-based index i of the fully extended string.
func letter(seed string, i int64) byte {
	l0 := int64(len(seed))
	for i >= l0 {
		t := i - l0
		n := int64((math.Sqrt(float64(8*t+1)) - 1) / 2) // smallest step n with n(n+1)/2 > t
		for n*(n+1)/2 <= t {
			n++
		}
		for n > 0 && (n-1)*n/2 > t {
			n--
		}
		k := t - (n-1)*n/2      // offset within the n letters appended at step n
		i = (n - 1) + (n - 1 - k) // they are letters n-1 .. 2n-2, reversed
	}
	return seed[i]
}

func password(seed string, start, length int64) string {
	out := make([]byte, length)
	for j := int64(0); j < length; j++ {
		out[j] = letter(seed, start-1+j)
	}
	return string(out)
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	seed, start, length := parse(path)
	fmt.Println(password(seed, start, length))
	fmt.Println(password(seed, start+shift, length))
}
