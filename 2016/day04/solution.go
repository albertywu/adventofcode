// Validate rooms by letter-frequency checksum; part 2 rotates names by the sector ID and finds the northpole room.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, _ := os.ReadFile(path)
	total, north := 0, -1
	for _, line := range strings.Split(string(data), "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		d := strings.LastIndex(line, "-")
		b := strings.Index(line, "[")
		body := line[:d]
		sector, _ := strconv.Atoi(line[d+1 : b])
		check := line[b+1 : len(line)-1]
		cnt := map[byte]int{}
		var letters []byte
		for i := 0; i < len(body); i++ {
			if body[i] == '-' {
				continue
			}
			if cnt[body[i]] == 0 {
				letters = append(letters, body[i])
			}
			cnt[body[i]]++
		}
		sort.Slice(letters, func(i, j int) bool {
			if cnt[letters[i]] != cnt[letters[j]] {
				return cnt[letters[i]] > cnt[letters[j]]
			}
			return letters[i] < letters[j]
		})
		if len(letters) > 5 {
			letters = letters[:5]
		}
		if string(letters) != check {
			continue
		}
		total += sector
		name := []byte(body)
		for i, ch := range name {
			if ch == '-' {
				name[i] = ' '
			} else {
				name[i] = byte((int(ch-'a')+sector)%26) + 'a'
			}
		}
		if strings.Contains(string(name), "northpole") {
			north = sector
		}
	}
	fmt.Println(total)
	fmt.Println(north)
}
