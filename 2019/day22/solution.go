// Day 22: every shuffle is a linear map x -> a*x + b (mod n) on card positions, and maps compose.
// Part 2 raises the map to the k-th power in closed form and inverts it (n is prime).
package main

import (
	"fmt"
	"math/bits"
	"os"
	"strconv"
	"strings"
)

func mulmod(a, b, n uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, rem := bits.Div64(hi%n, lo, n)
	return rem
}

func powmod(b, e, n uint64) uint64 {
	r := uint64(1)
	b %= n
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			r = mulmod(r, b, n)
		}
		b = mulmod(b, b, n)
	}
	return r
}

func inv(x, n uint64) uint64 { return powmod(x, n-2, n) } // n is prime

// shuffle returns (a, b) with position' = a*position + b (mod n).
func shuffle(lines []string, n uint64) (uint64, uint64) {
	a, b := uint64(1), uint64(0)
	for _, line := range lines {
		var ma, mb uint64
		f := strings.Fields(line)
		switch {
		case strings.HasPrefix(line, "deal into"):
			ma, mb = n-1, n-1
		case strings.HasPrefix(line, "cut"):
			v, _ := strconv.ParseInt(f[len(f)-1], 10, 64)
			ma = 1
			mb = uint64((-v%int64(n) + int64(n)) % int64(n))
		default:
			v, _ := strconv.ParseUint(f[len(f)-1], 10, 64)
			ma, mb = v%n, 0
		}
		// apply the new map after the existing one
		a, b = mulmod(ma, a, n), (mulmod(ma, b, n)+mb)%n
	}
	return a, b
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	a, b := shuffle(lines, 10007)
	fmt.Println((a*2019 + b) % 10007)

	const M, K = uint64(119315717514047), uint64(101741582076661)
	a, b = shuffle(lines, M)
	ak := powmod(a, K, M)
	bk := mulmod(mulmod(b, (ak+M-1)%M, M), inv((a+M-1)%M, M), M) // b * (a^k - 1) / (a - 1)
	// card c with a^k*c + bk == 2020
	fmt.Println(mulmod((2020+M-bk)%M, inv(ak, M), M))
}
