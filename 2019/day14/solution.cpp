// Day 14: ORE needed for n FUEL via demand propagation with leftovers; part 2 binary-searches n for 1e12 ORE.
#include <cstdio>
#include <fstream>
#include <map>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

typedef long long ll;
std::map<std::string, std::pair<ll, std::vector<std::pair<ll, std::string>>>> rx;

std::pair<ll, std::string> term(const std::string& s) {
    std::istringstream is(s);
    ll n; std::string name;
    is >> n >> name;
    return {n, name};
}

ll ore_for(ll fuel) {
    std::map<std::string, ll> need;
    need["FUEL"] = fuel;
    ll ore = 0;
    std::vector<std::string> todo{"FUEL"};
    while (!todo.empty()) {
        std::string c = todo.back(); todo.pop_back();
        ll n = need[c];
        if (n <= 0) continue;
        if (c == "ORE") { ore += n; need[c] = 0; continue; }
        auto& [q, ins] = rx[c];
        ll runs = (n + q - 1) / q;
        need[c] = n - runs * q;  // leftover stays as negative demand
        for (auto& [a, b] : ins) { need[b] += a * runs; todo.push_back(b); }
    }
    return ore;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    while (std::getline(f, line)) {
        if (line.empty()) continue;
        auto p = line.find(" => ");
        auto out = term(line.substr(p + 4));
        std::string lhs = line.substr(0, p), t;
        std::istringstream is(lhs);
        std::vector<std::pair<ll, std::string>> ins;
        while (std::getline(is, t, ',')) ins.push_back(term(t));
        rx[out.second] = {out.first, ins};
    }
    const ll LIMIT = 1000000000000LL;
    printf("%lld\n", ore_for(1));
    ll lo = 1, hi = 1;
    while (ore_for(hi) <= LIMIT) hi *= 2;
    while (lo < hi) {
        ll mid = (lo + hi + 1) / 2;
        if (ore_for(mid) <= LIMIT) lo = mid; else hi = mid - 1;
    }
    printf("%lld\n", lo);
}
