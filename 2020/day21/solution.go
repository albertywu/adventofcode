// Intersect ingredient sets per allergen; part 1 counts uses of non-candidates, part 2 resolves allergens by elimination.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	var foodIng [][]string
	cand := map[string]map[string]bool{}
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		parts := strings.Split(strings.TrimSuffix(l, ")"), " (contains ")
		ing := strings.Fields(parts[0])
		foodIng = append(foodIng, ing)
		set := map[string]bool{}
		for _, i := range ing {
			set[i] = true
		}
		for _, a := range strings.Split(parts[1], ", ") {
			if old, ok := cand[a]; ok {
				for i := range old {
					if !set[i] {
						delete(old, i)
					}
				}
			} else {
				cp := map[string]bool{}
				for i := range set {
					cp[i] = true
				}
				cand[a] = cp
			}
		}
	}
	risky := map[string]bool{}
	for _, s := range cand {
		for i := range s {
			risky[i] = true
		}
	}
	count := 0
	for _, ing := range foodIng {
		for _, i := range ing {
			if !risky[i] {
				count++
			}
		}
	}
	fmt.Println(count)
	res := map[string]string{}
	for len(cand) > 0 {
		for a, s := range cand {
			if len(s) == 1 {
				var ing string
				for i := range s {
					ing = i
				}
				res[a] = ing
				delete(cand, a)
				for _, o := range cand {
					delete(o, ing)
				}
				break
			}
		}
	}
	var als []string
	for a := range res {
		als = append(als, a)
	}
	sort.Strings(als)
	var out []string
	for _, a := range als {
		out = append(out, res[a])
	}
	fmt.Println(strings.Join(out, ","))
}
