# adventofcode

Solutions for https://adventofcode.com/, every day in five languages: Python, JavaScript, Go, Rust and C++.

## Layout

```
YEAR/dayNN/
  solution.py    python3 solution.py [input]
  solution.js    node solution.js [input]
  solution.go    go run solution.go [input]
  solution.rs    rustc -O --edition 2021 solution.rs && ./solution [input]
  solution.cpp   g++ -O2 -std=c++20 solution.cpp && ./a.out [input]
```

Each program reads the puzzle input (default `input.txt` in the day folder), uses only the standard
library, and prints two lines: the part 1 answer, then the part 2 answer.

Puzzle inputs and puzzle text are not committed ([AoC asks](https://adventofcode.com/about#faq_copying)).
Put your own input at `YEAR/dayNN/input.txt`.

```
tools/run.sh 2026 1          # build + run all five languages, check they agree
tools/run.sh 2026 1 rust     # just one
```

`times.csv` records how long each day took to solve (all five languages, start to commit).
Older solutions written before this layout are in git history (commit a6f8a83).
