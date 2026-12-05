// Dijkstra over burrow states (hallway + 4 room stacks). Moves: room top -> hallway stop, or hallway -> its own room
// (only when that room holds no strangers); entering a room is always taken greedily since it is never worse.
const fs = require("fs");

const COST = [1, 10, 100, 1000];
const DOORS = [2, 4, 6, 8];
const STOPS = [0, 1, 3, 5, 7, 9, 10];

class Heap {
  constructor() { this.a = []; }
  get size() { return this.a.length; }
  push(x) {
    const a = this.a; a.push(x);
    let i = a.length - 1;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (a[p][0] <= a[i][0]) break;
      [a[p], a[i]] = [a[i], a[p]]; i = p;
    }
  }
  pop() {
    const a = this.a, top = a[0], last = a.pop();
    if (a.length) {
      a[0] = last;
      let i = 0;
      for (;;) {
        let m = i; const l = 2 * i + 1, r = l + 1;
        if (l < a.length && a[l][0] < a[m][0]) m = l;
        if (r < a.length && a[r][0] < a[m][0]) m = r;
        if (m === i) break;
        [a[m], a[i]] = [a[i], a[m]]; i = m;
      }
    }
    return top;
  }
}

const key = (hall, rooms) => hall.join(",") + "|" + rooms.map((r) => r.join("")).join("|");

function solve(startRooms, depth) {
  const startHall = new Array(11).fill(-1);
  const pq = new Heap();
  const best = new Map();
  pq.push([0, startHall, startRooms]);
  best.set(key(startHall, startRooms), 0);
  while (pq.size) {
    const [cost, hall, rooms] = pq.pop();
    if (best.get(key(hall, rooms)) < cost) continue;
    if (rooms.every((r, i) => r.length === depth && r.every((a) => a === i))) return cost;
    const nxt = [];
    let entered = false;
    for (let i = 0; i < 11 && !entered; i++) {
      const t = hall[i];
      if (t < 0 || rooms[t].some((a) => a !== t)) continue;
      const lo = Math.min(i, DOORS[t]), hi = Math.max(i, DOORS[t]);
      let clear = true;
      for (let k = lo; k <= hi; k++) if (k !== i && hall[k] >= 0) clear = false;
      if (!clear) continue;
      const h = hall.slice(); h[i] = -1;
      const r = rooms.map((x) => x.slice()); r[t].push(t);
      nxt.push([cost + (hi - lo + depth - rooms[t].length) * COST[t], h, r]);
      entered = true;
    }
    if (!entered) {
      rooms.forEach((room, ri) => {
        if (!room.length || room.every((a) => a === ri)) return;
        const t = room[room.length - 1], door = DOORS[ri];
        for (const j of STOPS) {
          const lo = Math.min(j, door), hi = Math.max(j, door);
          let clear = true;
          for (let k = lo; k <= hi; k++) if (hall[k] >= 0) clear = false;
          if (!clear) continue;
          const h = hall.slice(); h[j] = t;
          const r = rooms.map((x) => x.slice()); r[ri].pop();
          nxt.push([cost + (hi - lo + depth - room.length + 1) * COST[t], h, r]);
        }
      });
    }
    for (const [c, h, r] of nxt) {
      const k = key(h, r);
      if (c < (best.has(k) ? best.get(k) : Infinity)) { best.set(k, c); pq.push([c, h, r]); }
    }
  }
}

const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const rows = [2, 3].map((n) => DOORS.map((x) => lines[n].charCodeAt(x + 1) - 65));
console.log(solve([0, 1, 2, 3].map((i) => [rows[1][i], rows[0][i]]), 2));
const extra = [[3, 3], [2, 1], [1, 0], [0, 2]];
console.log(solve([0, 1, 2, 3].map((i) => [rows[1][i], extra[i][1], extra[i][0], rows[0][i]]), 4));
