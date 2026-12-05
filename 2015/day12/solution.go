// Day 12: part 1 sums every integer via regex; part 2 walks the parsed JSON, skipping objects with a "red" value.
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"strconv"
)

func total(x any) int {
	switch v := x.(type) {
	case float64:
		return int(v)
	case []any:
		s := 0
		for _, e := range v {
			s += total(e)
		}
		return s
	case map[string]any:
		s := 0
		for _, e := range v {
			if str, ok := e.(string); ok && str == "red" {
				return 0
			}
			s += total(e)
		}
		return s
	}
	return 0
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	p1 := 0
	for _, m := range regexp.MustCompile(`-?\d+`).FindAll(b, -1) {
		n, _ := strconv.Atoi(string(m))
		p1 += n
	}
	var doc any
	if err := json.Unmarshal(b, &doc); err != nil {
		panic(err)
	}
	fmt.Println(p1)
	fmt.Println(total(doc))
}
