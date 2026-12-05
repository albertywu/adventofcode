// Eggnog: DP over (containers used, total liters); part 2 counts those using the fewest containers.
package main

import (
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
	var sizes []int
	for _, f := range strings.Fields(string(data)) {
		v, _ := strconv.Atoi(f)
		sizes = append(sizes, v)
	}
	const N = 150
	n := len(sizes)
	ways := make([][N + 1]int, n+1)
	ways[0][0] = 1
	for _, c := range sizes {
		for k := n - 1; k >= 0; k-- {
			for s := N - c; s >= 0; s-- {
				ways[k+1][s+c] += ways[k][s]
			}
		}
	}
	total, fewest := 0, 0
	for _, w := range ways {
		total += w[N]
		if fewest == 0 {
			fewest = w[N]
		}
	}
	fmt.Println(total)
	fmt.Println(fewest)
}
