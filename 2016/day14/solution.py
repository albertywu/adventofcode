# Lazily extend a list of (optionally stretched) MD5 hashes (in parallel blocks); a key is an index whose first
# triple char appears five times in a row in one of the next 1000 hashes.
import sys, re
from hashlib import md5
from multiprocessing import Pool

salt = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()

def h(args):
    i, stretch = args
    d = md5(f"{salt}{i}".encode()).hexdigest()
    for _ in range(stretch):
        d = md5(d.encode()).hexdigest()
    return d

def nth_key(pool, stretch, want=64):
    hashes, keys, i, block = [], 0, 0, 2048
    triple = re.compile(r"(.)\1\1")
    while True:
        while len(hashes) < i + 1001:
            hashes.extend(pool.map(h, [(j, stretch) for j in range(len(hashes), len(hashes) + block)], chunksize=64))
        m = triple.search(hashes[i])
        if m and any(m.group(1) * 5 in x for x in hashes[i + 1:i + 1001]):
            keys += 1
            if keys == want:
                return i
        i += 1

if __name__ == "__main__":
    with Pool() as pool:
        print(nth_key(pool, 0))
        print(nth_key(pool, 2016))
