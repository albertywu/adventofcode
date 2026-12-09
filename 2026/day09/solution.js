// Every non-# tile is a trace with exactly two connections. Model each pair of
// neighbouring trace tiles as an edge that is on, off or unknown, and propagate:
//   - a tile with two on edges turns its other edges off;
//   - a tile whose on + unknown edges number exactly two turns them all on.
// A tile's shape is known once all its edges are known.
// Part 1 uses only those rules. Part 2 also needs one closed loop through every tile:
// an edge joining the two ends of the same path is off unless it closes the full
// loop. If propagation stalls, branch on an edge (undoing through a trail).
const fs = require("fs");

const UP = 1, RIGHT = 2, DOWN = 4, LEFT = 8;
const SHAPES = { "|": UP | DOWN, "-": LEFT | RIGHT, F: DOWN | RIGHT, 7: DOWN | LEFT, L: UP | RIGHT, J: UP | LEFT };
const BY_MASK = Object.fromEntries(Object.entries(SHAPES).map(([s, m]) => [m, s]));
const COST = { "|": 2, "-": 3, F: 5, 7: 7, L: 11, J: 13 };
const OPPOSITE = { [RIGHT]: LEFT, [DOWN]: UP };

class Contradiction extends Error {}

class Board {
  constructor(grid, loop) {
    this.loop = loop;
    const cid = new Map();
    const key = (r, c) => r * 100000 + c;
    this.pos = [];
    grid.forEach((row, r) => [...row].forEach((ch, c) => {
      if (ch !== "#") { cid.set(key(r, c), this.pos.length); this.pos.push([r, c]); }
    }));
    this.n = this.pos.length;
    this.eu = []; this.ev = []; this.edir = [];
    this.inc = Array.from({ length: this.n }, () => []);
    this.pos.forEach(([r, c], i) => {
      for (const [d, dr, dc] of [[RIGHT, 0, 1], [DOWN, 1, 0]]) {
        const j = cid.get(key(r + dr, c + dc));
        if (j !== undefined) {
          const e = this.eu.length;
          this.eu.push(i); this.ev.push(j); this.edir.push(d);
          this.inc[i].push(e); this.inc[j].push(e);
        }
      }
    });
    this.state = new Array(this.eu.length).fill(-1);
    this.end = Array.from({ length: this.n }, (_, i) => i); // for a path endpoint: the other endpoint
    this.on = 0;
    this.trail = []; this.queue = [];
    this.pos.forEach(([r, c], i) => {
      const ch = grid[r][c];
      if (ch in SHAPES) {
        let have = 0;
        for (const e of this.inc[i]) {
          const d = this.direction(e, i);
          have |= d;
          this.set(e, SHAPES[ch] & d ? 1 : 0);
        }
        if (SHAPES[ch] & ~have) throw new Contradiction("fixed tile points at an obstruction");
      }
      this.queue.push(i);
    });
    this.propagate();
  }

  direction(e, x) { return x === this.eu[e] ? this.edir[e] : OPPOSITE[this.edir[e]]; }

  set(e, val) {
    if (this.state[e] === val) return;
    if (this.state[e] !== -1) throw new Contradiction();
    this.state[e] = val;
    this.trail.push(["edge", e]);
    const u = this.eu[e], v = this.ev[e];
    if (val === 1) {
      this.on++;
      this.trail.push(["on"]);
      if (this.loop) {
        const a = this.end[u], b = this.end[v];
        if (a === v) { // this edge closes a loop: it must be the whole board
          if (this.on !== this.n) throw new Contradiction();
        } else {
          this.trail.push(["end", a, this.end[a]], ["end", b, this.end[b]]);
          this.end[a] = b; this.end[b] = a;
          if (this.on + 1 !== this.n) { // joining a and b now would close a short loop
            for (const f of this.inc[a]) {
              if (this.state[f] === -1 && (this.eu[f] === b || this.ev[f] === b)) this.set(f, 0);
            }
          }
        }
      }
    }
    this.queue.push(u, v);
  }

  propagate() {
    while (this.queue.length) {
      const x = this.queue.pop();
      let on = 0, unknown = 0;
      for (const e of this.inc[x]) { on += this.state[e] === 1; unknown += this.state[e] === -1; }
      if (on > 2 || on + unknown < 2) throw new Contradiction();
      if (unknown && (on === 2 || on + unknown === 2)) {
        const val = on === 2 ? 0 : 1;
        for (const e of this.inc[x]) if (this.state[e] === -1) this.set(e, val);
      }
    }
  }

  undo(mark) {
    this.queue.length = 0;
    while (this.trail.length > mark) {
      const t = this.trail.pop();
      if (t[0] === "edge") this.state[t[1]] = -1;
      else if (t[0] === "on") this.on--;
      else this.end[t[1]] = t[2];
    }
  }

  // Depth-first search over unknown edges until every tile has its two edges.
  search() {
    const e = this.state.indexOf(-1);
    if (e < 0) return this.on === this.n;
    for (const val of [1, 0]) {
      const mark = this.trail.length;
      try {
        this.set(e, val);
        this.propagate();
        if (this.search()) return true;
      } catch (err) {
        if (!(err instanceof Contradiction)) throw err;
      }
      this.undo(mark);
    }
    return false;
  }

  printTime() {
    let total = 0;
    this.pos.forEach(([r, c], i) => {
      if (this.inc[i].every((e) => this.state[e] !== -1)) {
        let mask = 0;
        for (const e of this.inc[i]) if (this.state[e] === 1) mask |= this.direction(e, i);
        total += COST[BY_MASK[mask]] * (1 + r + 1000 * c);
      }
    });
    return total;
  }
}

const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
console.log(new Board(grid, false).printTime());
const full = new Board(grid, true);
if (!full.search()) throw new Contradiction("no single loop");
console.log(full.printTime());
