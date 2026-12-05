// Recursive-descent evaluator; part 1: + and * share precedence, part 2: + binds tighter than *.
package main

import (
	"fmt"
	"os"
	"strings"
)

type parser struct {
	toks []string
	pos  int
	adv  bool
}

func (p *parser) more() bool { return p.pos < len(p.toks) }

func (p *parser) atom() int64 {
	t := p.toks[p.pos]
	p.pos++
	if t == "(" {
		var v int64
		if p.adv {
			v = p.mul()
		} else {
			v = p.flat()
		}
		p.pos++
		return v
	}
	var n int64
	fmt.Sscanf(t, "%d", &n)
	return n
}

func (p *parser) flat() int64 {
	v := p.atom()
	for p.more() && (p.toks[p.pos] == "+" || p.toks[p.pos] == "*") {
		op := p.toks[p.pos]
		p.pos++
		r := p.atom()
		if op == "+" {
			v += r
		} else {
			v *= r
		}
	}
	return v
}

func (p *parser) add() int64 {
	v := p.atom()
	for p.more() && p.toks[p.pos] == "+" {
		p.pos++
		v += p.atom()
	}
	return v
}

func (p *parser) mul() int64 {
	v := p.add()
	for p.more() && p.toks[p.pos] == "*" {
		p.pos++
		v *= p.add()
	}
	return v
}

func evaluate(s string, adv bool) int64 {
	s = strings.ReplaceAll(strings.ReplaceAll(s, "(", "( "), ")", " )")
	p := &parser{toks: strings.Fields(s), adv: adv}
	if adv {
		return p.mul()
	}
	return p.flat()
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var a, b int64
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		a += evaluate(l, false)
		b += evaluate(l, true)
	}
	fmt.Println(a)
	fmt.Println(b)
}
