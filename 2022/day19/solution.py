# Day 19: DFS over "which robot to build next" (skipping idle minutes), capping robot counts at the max useful
# per resource and pruning with an optimistic geode bound.
import sys, re

def solve(bp, minutes):
    _, ore_o, clay_o, obs_o, obs_c, geo_o, geo_b = bp
    max_ore = max(ore_o, clay_o, obs_o, geo_o)
    best = 0
    def dfs(t, ore, clay, obs, r_ore, r_clay, r_obs, geodes):
        nonlocal best
        # geodes at the end if we do nothing more are already banked in `geodes` (counted when robot is built)
        if geodes > best: best = geodes
        if geodes + t * (t - 1) // 2 <= best: return
        # geode robot
        if r_obs:
            w = max(0, -(-(geo_o - ore) // r_ore), -(-(geo_b - obs) // r_obs)) + 1
            if w < t:
                dfs(t - w, ore + r_ore * w - geo_o, clay + r_clay * w, obs + r_obs * w - geo_b, r_ore, r_clay, r_obs, geodes + t - w)
        if r_clay and r_obs < obs_c:
            w = max(0, -(-(obs_o - ore) // r_ore), -(-(obs_c - clay) // r_clay)) + 1
            if w < t - 1:
                dfs(t - w, ore + r_ore * w - obs_o, clay + r_clay * w - obs_c, obs + r_obs * w, r_ore, r_clay, r_obs + 1, geodes)
        if r_clay < obs_c:
            w = max(0, -(-(clay_o - ore) // r_ore)) + 1
            if w < t - 2:
                dfs(t - w, ore + r_ore * w - clay_o, clay + r_clay * w, obs + r_obs * w, r_ore, r_clay + 1, r_obs, geodes)
        if r_ore < max_ore:
            w = max(0, -(-(ore_o - ore) // r_ore)) + 1
            if w < t - 1:
                dfs(t - w, ore + r_ore * w - ore_o, clay + r_clay * w, obs + r_obs * w, r_ore + 1, r_clay, r_obs, geodes)
    dfs(minutes, 0, 0, 0, 1, 0, 0, 0)
    return best

text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()
bps = [list(map(int, re.findall(r"\d+", c))) for c in text.split("Blueprint")[1:]]
print(sum(bp[0] * solve(bp, 24) for bp in bps))
p = 1
for bp in bps[:3]: p *= solve(bp, 32)
print(p)
