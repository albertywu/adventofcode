// Day 4: passports are blank-line separated key:value records; part 1 needs 7 fields, part 2 validates values.
package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

func num(s string, lo, hi int) bool {
	n, err := strconv.Atoi(s)
	return err == nil && n >= lo && n <= hi
}

var hgtRe = regexp.MustCompile(`^(\d+)(cm|in)$`)
var hclRe = regexp.MustCompile(`^#[0-9a-f]{6}$`)
var pidRe = regexp.MustCompile(`^\d{9}$`)

var keys = []string{"byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"}

func valid(k, s string) bool {
	switch k {
	case "byr":
		return num(s, 1920, 2002)
	case "iyr":
		return num(s, 2010, 2020)
	case "eyr":
		return num(s, 2020, 2030)
	case "hgt":
		m := hgtRe.FindStringSubmatch(s)
		if m == nil {
			return false
		}
		if m[2] == "cm" {
			return num(m[1], 150, 193)
		}
		return num(m[1], 59, 76)
	case "hcl":
		return hclRe.MatchString(s)
	case "ecl":
		switch s {
		case "amb", "blu", "brn", "gry", "grn", "hzl", "oth":
			return true
		}
		return false
	case "pid":
		return pidRe.MatchString(s)
	}
	return false
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	p1, p2 := 0, 0
	for _, rec := range strings.Split(strings.TrimSpace(string(data)), "\n\n") {
		f := map[string]string{}
		for _, x := range strings.Fields(rec) {
			kv := strings.SplitN(x, ":", 2)
			f[kv[0]] = kv[1]
		}
		ok1, ok2 := true, true
		for _, k := range keys {
			v, has := f[k]
			if !has {
				ok1, ok2 = false, false
				break
			}
			if !valid(k, v) {
				ok2 = false
			}
		}
		if ok1 {
			p1++
		}
		if ok2 {
			p2++
		}
	}
	fmt.Println(p1)
	fmt.Println(p2)
}
