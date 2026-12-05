// Recursive-descent parse of the BITS bitstream; returns version sum and value per packet.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

typedef long long ll;
string bits;

ll num(size_t from, size_t to) {
    ll v = 0;
    for (size_t i = from; i < to; i++) v = v * 2 + (bits[i] - '0');
    return v;
}

// Parses the packet at pos; advances pos, adds versions to vsum, returns the packet value.
ll parse(size_t& pos, ll& vsum) {
    vsum += num(pos, pos + 3);
    int typeId = num(pos + 3, pos + 6);
    pos += 6;
    if (typeId == 4) {
        ll value = 0;
        for (;;) {
            bool last = bits[pos] == '0';
            value = value * 16 + num(pos + 1, pos + 5);
            pos += 5;
            if (last) break;
        }
        return value;
    }
    vector<ll> vals;
    if (bits[pos] == '0') {
        size_t end = pos + 16 + num(pos + 1, pos + 16);
        pos += 16;
        while (pos < end) vals.push_back(parse(pos, vsum));
    } else {
        ll count = num(pos + 1, pos + 12);
        pos += 12;
        for (ll i = 0; i < count; i++) vals.push_back(parse(pos, vsum));
    }
    ll value = 0;
    switch (typeId) {
        case 0: for (ll x : vals) value += x; break;
        case 1: value = 1; for (ll x : vals) value *= x; break;
        case 2: value = *min_element(vals.begin(), vals.end()); break;
        case 3: value = *max_element(vals.begin(), vals.end()); break;
        case 5: value = vals[0] > vals[1]; break;
        case 6: value = vals[0] < vals[1]; break;
        default: value = vals[0] == vals[1];
    }
    return value;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string hex;
    in >> hex;
    for (char c : hex) {
        int v = isdigit(c) ? c - '0' : c - 'A' + 10;
        for (int i = 3; i >= 0; i--) bits += ((v >> i) & 1) ? '1' : '0';
    }
    size_t pos = 0;
    ll vsum = 0;
    ll value = parse(pos, vsum);
    cout << vsum << "\n" << value << "\n";
}
