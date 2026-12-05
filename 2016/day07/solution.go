// Split each address into supernet/hypernet parts; TLS = ABBA outside only, SSL = ABA outside with matching BAB inside.
package main

import (
	"fmt"
	"os"
	"strings"
)

func abba(s string) bool {
	for i := 0; i+3 < len(s); i++ {
		if s[i] == s[i+3] && s[i+1] == s[i+2] && s[i] != s[i+1] {
			return true
		}
	}
	return false
}

func abas(s string) []string {
	var r []string
	for i := 0; i+2 < len(s); i++ {
		if s[i] == s[i+2] && s[i] != s[i+1] {
			r = append(r, s[i:i+3])
		}
	}
	return r
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, l := range strings.Fields(string(data)) {
		var out, hyp []string
		cur := ""
		for _, ch := range l {
			switch ch {
			case '[':
				out = append(out, cur)
				cur = ""
			case ']':
				hyp = append(hyp, cur)
				cur = ""
			default:
				cur += string(ch)
			}
		}
		out = append(out, cur)
		anyOut, anyHyp := false, false
		for _, o := range out {
			anyOut = anyOut || abba(o)
		}
		for _, h := range hyp {
			anyHyp = anyHyp || abba(h)
		}
		if anyOut && !anyHyp {
			p1++
		}
		hs := map[string]bool{}
		for _, h := range hyp {
			for _, a := range abas(h) {
				hs[a] = true
			}
		}
		ssl := false
		for _, o := range out {
			for _, a := range abas(o) {
				if hs[string([]byte{a[1], a[0], a[1]})] {
					ssl = true
				}
			}
		}
		if ssl {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
