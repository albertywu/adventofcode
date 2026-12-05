#!/usr/bin/env python3
"""Advent of Code client shared by every solver. Polite by design: one global lock,
>= MIN_GAP seconds between requests across all processes, everything cached.

  tools/aoc.py input  YEAR DAY            -> YEAR/dayNN/input.txt (cached)
  tools/aoc.py puzzle YEAR DAY            -> .puzzles/YEAR/dayNN.md (refetch to see part 2) + known answers
  tools/aoc.py submit YEAR DAY LEVEL ANS  -> verdict; waits out cooldowns; never resubmits a known answer
  tools/aoc.py answers YEAR DAY           -> accepted answers so far (from site page + local log)
Session cookie: ~/.config/aoc/session
"""
import fcntl, html, json, os, re, sys, time, urllib.parse, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CONF = os.path.expanduser("~/.config/aoc")
UA = "github.com/albertywu/adventofcode (personal solver; contact via GitHub)"
MIN_GAP = 2.5

def day_dir(y, d): return os.path.join(ROOT, str(y), "day%02d" % int(d))

def req(url, data=None):
    sess = open(os.path.join(CONF, "session")).read().strip()
    with open(os.path.join(CONF, "throttle.lock"), "a+") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        lk.seek(0); last = float(lk.read() or 0)
        wait = last + MIN_GAP - time.time()
        if wait > 0: time.sleep(wait)
        try:
            r = urllib.request.Request(url, data=data, headers={"Cookie": "session=" + sess, "User-Agent": UA})
            return urllib.request.urlopen(r, timeout=60).read().decode()
        finally:
            lk.seek(0); lk.truncate(); lk.write(str(time.time())); lk.flush()

def to_text(h):
    arts = re.findall(r"<article.*?</article>", h, re.S)
    body = "\n\n".join(arts) if arts else (re.findall(r"<main>(.*?)</main>", h, re.S) or [h])[0]
    body = re.sub(r"<pre><code>(.*?)</code></pre>", lambda m: "\n```\n" + m.group(1) + "\n```\n", body, flags=re.S)
    body = re.sub(r"<h2[^>]*>(.*?)</h2>", r"\n## \1\n", body)
    body = re.sub(r"<li>", "\n- ", body)
    body = re.sub(r"<(?:p|/p|br ?/?)>", "\n", body)
    return html.unescape(re.sub(r"<[^>]+>", "", body)).strip()

def log_path(y, d): return os.path.join(ROOT, ".answers", "%s-%02d.json" % (y, int(d)))
def load_log(y, d):
    try: return json.load(open(log_path(y, d)))
    except (OSError, ValueError): return {"1": {"ok": None, "bad": []}, "2": {"ok": None, "bad": []}}
def save_log(y, d, lg):
    os.makedirs(os.path.dirname(log_path(y, d)), exist_ok=True)
    json.dump(lg, open(log_path(y, d), "w"), indent=1)

def puzzle(y, d):
    h = req("https://adventofcode.com/%s/day/%s" % (y, int(d)))
    p = os.path.join(ROOT, ".puzzles", str(y), "day%02d.md" % int(d))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w").write(to_text(h) + "\n")
    known = re.findall(r"Your puzzle answer was <code>(.*?)</code>", h)
    lg = load_log(y, d)
    for i, a in enumerate(known[:2]): lg[str(i + 1)]["ok"] = html.unescape(a)
    save_log(y, d, lg)
    return p, known, h

def main(a):
    cmd, y, d = a[0], a[1], a[2]
    if cmd == "input":
        p = os.path.join(day_dir(y, d), "input.txt")
        if not os.path.exists(p) or os.path.getsize(p) == 0:
            os.makedirs(os.path.dirname(p), exist_ok=True)
            data = req("https://adventofcode.com/%s/day/%s/input" % (y, int(d)))  # fetch first: never leave an empty file
            open(p + ".tmp", "w").write(data); os.replace(p + ".tmp", p)
        print(p)
    elif cmd == "puzzle":
        p, known, h = puzzle(y, d)
        print(p)
        print("parts visible:", 2 if "--- Part Two ---" in h else 1, "| accepted answers on site:", known)
    elif cmd == "answers":
        lg = load_log(y, d)
        print(json.dumps({k: v["ok"] for k, v in lg.items()}))
    elif cmd == "submit":
        lv, ans = a[3], a[4].strip()
        lg = load_log(y, d)
        if lg[lv]["ok"] is not None:
            print("ALREADY ACCEPTED:", lg[lv]["ok"], "(match)" if lg[lv]["ok"] == ans else "(DIFFERENT from yours)"); return
        if ans in lg[lv]["bad"]:
            print("KNOWN WRONG, not resubmitting:", ans); return
        while True:
            t = to_text(req("https://adventofcode.com/%s/day/%s/answer" % (y, int(d)),
                            urllib.parse.urlencode({"level": lv, "answer": ans}).encode()))
            m = re.search(r"You have (?:(\d+)m )?(\d+)s left to wait", t)
            if "answer too recently" in t and m:
                time.sleep(int(m.group(1) or 0) * 60 + int(m.group(2)) + 1); continue
            break
        if "That's the right answer" in t: lg[lv]["ok"] = ans; verdict = "RIGHT"
        elif "finished every puzzle" in t or "all fifty stars" in t or "all 50 stars" in t or "Congratulations!" in t: lg[lv]["ok"] = "*"; verdict = "RIGHT (final star: year complete)"
        elif "That's not the right answer" in t: lg[lv]["bad"].append(ans); verdict = "WRONG"
        elif "Did you already complete it" in t or "You don't seem to be solving the right level" in t:
            verdict = "ALREADY DONE (refetch puzzle to read the accepted answer)"
        else: verdict = "UNKNOWN"
        save_log(y, d, lg)
        print(verdict + ":", re.sub(r"\s+", " ", t)[:300])
    else:
        print(__doc__); sys.exit(2)

if __name__ == "__main__": main(sys.argv[1:])
