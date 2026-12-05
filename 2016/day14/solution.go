// Lazily extend a list of (optionally stretched) MD5 hashes in parallel blocks; a key is an index whose first
// triple char appears five times in a row in one of the next 1000 hashes.
package main

import (
	"crypto/md5"
	"encoding/hex"
	"fmt"
	"os"
	"runtime"
	"strconv"
	"strings"
	"sync"
)

type info struct {
	triple int // first triple hex digit, or -1
	quint  int // bitmask of digits appearing 5 in a row
}

func analyse(s []byte) info {
	r := info{triple: -1}
	for i := 0; i+2 < len(s); i++ {
		if s[i] == s[i+1] && s[i] == s[i+2] {
			v := int(strings.IndexByte("0123456789abcdef", s[i]))
			if r.triple < 0 {
				r.triple = v
			}
			if i+4 < len(s) && s[i] == s[i+3] && s[i] == s[i+4] {
				r.quint |= 1 << v
			}
		}
	}
	return r
}

func hashInfo(salt string, i, stretch int) info {
	sum := md5.Sum([]byte(salt + strconv.Itoa(i)))
	buf := make([]byte, 32)
	hex.Encode(buf, sum[:])
	for k := 0; k < stretch; k++ {
		sum = md5.Sum(buf)
		hex.Encode(buf, sum[:])
	}
	return analyse(buf)
}

func nthKey(salt string, stretch, want int) int {
	var infos []info
	keys := 0
	const block = 2048
	workers := runtime.NumCPU()
	for i := 0; ; i++ {
		for len(infos) < i+1001 {
			start := len(infos)
			out := make([]info, block)
			var wg sync.WaitGroup
			for w := 0; w < workers; w++ {
				wg.Add(1)
				go func(w int) {
					defer wg.Done()
					for j := w; j < block; j += workers {
						out[j] = hashInfo(salt, start+j, stretch)
					}
				}(w)
			}
			wg.Wait()
			infos = append(infos, out...)
		}
		if t := infos[i].triple; t >= 0 {
			for j := i + 1; j <= i+1000; j++ {
				if infos[j].quint>>t&1 == 1 {
					keys++
					break
				}
			}
			if keys == want {
				return i
			}
		}
	}
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	b, _ := os.ReadFile(path)
	salt := strings.TrimSpace(string(b))
	fmt.Println(nthKey(salt, 0, 64))
	fmt.Println(nthKey(salt, 2016, 64))
}
