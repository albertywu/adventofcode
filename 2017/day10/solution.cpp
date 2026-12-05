// Knot hash: p1 = one round on comma-separated lengths; p2 = 64 rounds on ASCII bytes + suffix, xor-densed to hex.
#include <bits/stdc++.h>
using namespace std;

vector<int> rounds(const vector<int>& lengths, int n) {
    vector<int> lst(256);
    iota(lst.begin(), lst.end(), 0);
    int pos = 0, skip = 0;
    for (int r = 0; r < n; r++)
        for (int l : lengths) {
            for (int i = 0; i < l / 2; i++) swap(lst[(pos + i) % 256], lst[(pos + l - 1 - i) % 256]);
            pos = (pos + l + skip) % 256;
            skip++;
        }
    return lst;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string raw((istreambuf_iterator<char>(f)), istreambuf_iterator<char>());
    while (!raw.empty() && isspace((unsigned char)raw.back())) raw.pop_back();
    size_t s = 0;
    while (s < raw.size() && isspace((unsigned char)raw[s])) s++;
    raw = raw.substr(s);
    vector<int> nums;
    stringstream ss(raw);
    string tok;
    while (getline(ss, tok, ',')) nums.push_back(stoi(tok));
    auto l = rounds(nums, 1);
    printf("%d\n", l[0] * l[1]);
    vector<int> bs(raw.begin(), raw.end());
    for (int v : {17, 31, 73, 47, 23}) bs.push_back(v);
    auto sparse = rounds(bs, 64);
    string out;
    for (int i = 0; i < 16; i++) {
        int x = 0;
        for (int j = 0; j < 16; j++) x ^= sparse[i * 16 + j];
        char b[3];
        snprintf(b, 3, "%02x", x);
        out += b;
    }
    puts(out.c_str());
}
