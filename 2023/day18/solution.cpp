// Day 18: area of the dug loop = shoelace area + half the perimeter + 1 (Pick's theorem). Part 2 decodes steps from the hex colour.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
struct Step { ll dx, dy, n; };

ll area(const vector<Step>& steps) {
    ll x = 0, y = 0, twice = 0, perim = 0;
    for (auto& s : steps) {
        ll nx = x + s.dx * s.n, ny = y + s.dy * s.n;
        twice += x * ny - nx * y;
        perim += s.n;
        x = nx; y = ny;
    }
    return llabs(twice) / 2 + perim / 2 + 1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    const ll hex[4][2] = {{1, 0}, {0, 1}, {-1, 0}, {0, -1}};
    vector<Step> s1, s2;
    string d, col;
    ll n;
    while (in >> d >> n >> col) {
        ll dx = d == "R" ? 1 : d == "L" ? -1 : 0, dy = d == "D" ? 1 : d == "U" ? -1 : 0;
        s1.push_back({dx, dy, n});
        // col looks like (#70c710)
        ll dist = stoll(col.substr(2, 5), nullptr, 16);
        int h = col[7] - '0';
        s2.push_back({hex[h][0], hex[h][1], dist});
    }
    printf("%lld\n%lld\n", area(s1), area(s2));
}
