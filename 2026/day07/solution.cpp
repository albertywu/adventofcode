// Every instruction is a linear equation (per axis) between location coordinates:
//   X is at a,b -> X = a;  Y is +dx,+dy from X -> Y - X = dx;  Z is between X and Y -> 2Z - X - Y = 0.
// Names can be described more than once, so the system is solved jointly: sparse
// Gauss-Jordan elimination modulo a prime. A location is known when its pivot row has
// no free variables left; answers are small integers, mapped back as signed values.
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>

using namespace std;
using ll = long long;
using Row = map<int, ll>;

const ll P = 2147483647;  // 2^31 - 1

ll md(ll a) { return ((a % P) + P) % P; }

ll inverse(ll a) {
    ll r = 1, e = P - 2;
    while (e > 0) {
        if (e & 1) r = r * a % P;
        a = a * a % P;
        e >>= 1;
    }
    return r;
}

struct Eq {
    Row row;
    ll rhs[2];
};

ll num(const string& s) { return stoll(s[0] == '+' ? s.substr(1) : s); }

vector<Eq> parse(const string& path, unordered_map<string, int>& ids) {
    ifstream in(path);
    if (!in) throw runtime_error("cannot read " + path);
    auto id = [&](const string& n) {
        auto it = ids.find(n);
        if (it != ids.end()) return it->second;
        int v = ids.size();
        ids[n] = v;
        return v;
    };
    vector<Eq> eqs;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        vector<string> w;
        string t;
        while (ss >> t) w.push_back(t);
        if (w.empty()) continue;
        // "N is at x,y" | "N is dx,dy from M" | "N is between A and B"
        if (w[2] == "at" || (w.size() == 5 && w[3] == "from")) {
            const string& xy = w[2] == "at" ? w[3] : w[2];
            auto comma = xy.find(',');
            Eq e;
            e.rhs[0] = num(xy.substr(0, comma));
            e.rhs[1] = num(xy.substr(comma + 1));
            e.row[id(w[0])] = 1;
            if (w[2] != "at") e.row[id(w[4])] -= 1;
            eqs.push_back(e);
        } else if (w[2] == "between") {
            Eq e{};
            e.row[id(w[0])] += 2;
            e.row[id(w[3])] -= 1;
            e.row[id(w[5])] -= 1;
            for (auto it = e.row.begin(); it != e.row.end();) it = it->second == 0 ? e.row.erase(it) : next(it);
            eqs.push_back(e);
        } else {
            throw runtime_error("bad line: " + line);
        }
    }
    return eqs;
}

// row -= c * other, mod P.
void subScaled(Row& row, ll c, const Row& other) {
    for (auto& [k, b] : other) {
        ll nv = md((row.count(k) ? row[k] : 0) - c * b % P);
        if (nv) row[k] = nv;
        else row.erase(k);
    }
}

// Known coordinates on one axis: var id -> value.
map<int, ll> solve(const vector<Eq>& eqs, int axis) {
    map<int, pair<Row, ll>> piv;  // pivot -> (row without pivot, rhs)
    for (auto& e : eqs) {
        Row row;
        for (auto& [k, v] : e.row) row[k] = md(v);
        ll r = md(e.rhs[axis]);
        vector<int> hit;
        for (auto& [k, v] : row)
            if (piv.count(k)) hit.push_back(k);
        for (int v : hit) {
            ll c = row[v];
            row.erase(v);
            subScaled(row, c, piv[v].first);
            r = md(r - c * piv[v].second % P);
        }
        if (row.empty()) continue;  // redundant (consistent) equation
        int p = row.begin()->first;
        ll inv = inverse(row[p]);
        row.erase(p);
        for (auto& [k, v] : row) v = v * inv % P;
        r = r * inv % P;
        for (auto& [v, pr] : piv) {
            auto it = pr.first.find(p);
            if (it != pr.first.end()) {
                ll c = it->second;
                pr.first.erase(it);
                subScaled(pr.first, c, row);
                pr.second = md(pr.second - c * r % P);
            }
        }
        piv[p] = {row, r};
    }
    map<int, ll> known;
    for (auto& [v, pr] : piv)
        if (pr.first.empty()) known[v] = pr.second > P / 2 ? pr.second - P : pr.second;
    return known;
}

int main(int argc, char** argv) {
    unordered_map<string, int> ids;
    auto eqs = parse(argc > 1 ? argv[1] : "input.txt", ids);
    auto xs = solve(eqs, 0), ys = solve(eqs, 1);
    auto where = [&](const string& n) -> string {
        auto it = ids.find(n);
        if (it == ids.end() || !xs.count(it->second) || !ys.count(it->second)) return "unknown";
        return to_string(xs[it->second]) + "," + to_string(ys[it->second]);
    };
    cout << where("SHOVEL") << "\n" << where("X") << "\n";
}
