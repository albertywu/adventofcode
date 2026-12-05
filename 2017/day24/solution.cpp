// DFS over all bridges; part 1 = max strength, part 2 = max (length, strength).
#include <cstdio>
#include <fstream>
#include <vector>
#include <utility>
using namespace std;

static vector<pair<int, int>> comps;
static vector<bool> used;
static int best1 = 0, bestLen = 0, bestStr = 0;

static void dfs(int port, int strength, int length) {
    if (strength > best1) best1 = strength;
    if (length > bestLen || (length == bestLen && strength > bestStr)) { bestLen = length; bestStr = strength; }
    for (size_t i = 0; i < comps.size(); i++) {
        auto [a, b] = comps[i];
        if (!used[i] && (a == port || b == port)) {
            used[i] = true;
            dfs(a == port ? b : a, strength + a + b, length + 1);
            used[i] = false;
        }
    }
}

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int a, b; char slash;
    while (in >> a >> slash >> b) comps.push_back({a, b});
    used.assign(comps.size(), false);
    dfs(0, 0, 0);
    printf("%d\n%d\n", best1, bestStr);
}
